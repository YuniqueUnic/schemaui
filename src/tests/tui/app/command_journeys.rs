use std::sync::{Arc, Mutex};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

use crate::{
    CommandOutcome, UiOptions,
    tests::tui::fixtures::{runtime_form_state, screen},
    tui::app::App,
};

fn options_with(extra: &[Value]) -> UiOptions {
    let mut bindings: Vec<Value> = serde_json::from_str(UiOptions::builtin_keymap_json()).unwrap();
    bindings.extend_from_slice(extra);
    UiOptions::default()
        .with_keymap_json(&serde_json::to_string(&bindings).unwrap())
        .unwrap()
}

fn configured(schema: Value, data: Value, options: UiOptions) -> App {
    let mut form = runtime_form_state(&schema);
    form.initialize_document(&data).unwrap();
    App::new(form, jsonschema::validator_for(&schema).unwrap(), options)
}

fn key(app: &mut App, key: KeyCode, modifiers: KeyModifiers) {
    app.handle_key(KeyEvent::new(key, modifiers)).unwrap();
}

fn ctrl(app: &mut App, ch: char) {
    key(app, KeyCode::Char(ch), KeyModifiers::CONTROL);
}

fn host_binding(name: &str, combo: &str) -> Value {
    json!({"id":name,"description":name,"contexts":["default"],"combos":[combo],
        "action":{"kind":"host","name":format!("host:{name}")}})
}

#[test]
fn host_registration_and_bindings_are_checked_without_opening_a_terminal() {
    let noop = |_: &str, _: Option<&Value>| CommandOutcome::Unchanged;
    let raw = serde_json::to_string(&[host_binding("example", "Ctrl+G")]).unwrap();
    for (first, second) in [
        ("Ctrl+G", "Control+Shift+g"),
        ("BackTab", "Shift+Tab"),
        ("Ctrl+BackTab", "Control+Shift+Tab"),
    ] {
        let collision = json!([host_binding("first", first), host_binding("second", second)]);
        let error = UiOptions::default()
            .with_keymap_json(&collision.to_string())
            .expect_err("equivalent chords in the same context should conflict")
            .to_string();
        for expected in ["first", "second", second, "conflicts"] {
            assert!(error.contains(expected), "{error}");
        }
    }
    let mut other_context = host_binding("second", "Ctrl+G");
    other_context["contexts"] = json!(["boolean"]);
    UiOptions::default()
        .with_keymap_json(&json!([host_binding("first", "Ctrl+G"), other_context]).to_string())
        .unwrap();
    let unregistered = UiOptions::default().with_keymap_json(&raw).unwrap();
    assert!(
        unregistered
            .validate_commands()
            .unwrap_err()
            .to_string()
            .contains("host:example")
    );
    unregistered
        .with_host_command("host:example", noop)
        .unwrap()
        .validate_commands()
        .unwrap();

    let registered = UiOptions::default()
        .with_host_command("host:example", noop)
        .unwrap();
    registered
        .clone()
        .with_keymap_json(&raw)
        .unwrap()
        .validate_commands()
        .unwrap();
    assert!(
        registered
            .clone()
            .with_host_command("host:example", noop)
            .unwrap_err()
            .to_string()
            .contains("duplicate")
    );
    for invalid in ["save", "host:", "host:invalid name", "host:1st"] {
        assert!(registered.clone().with_host_command(invalid, noop).is_err());
    }
    let mut modal = host_binding("example", "Ctrl+G");
    modal["contexts"] = json!(["help"]);
    let modal = registered
        .with_keymap_json(&json!([modal]).to_string())
        .unwrap();
    assert!(
        modal
            .validate_commands()
            .unwrap_err()
            .to_string()
            .contains("focused field")
    );
}

#[test]
fn shifted_keys_edit_the_active_multiline_field_and_range_endpoint() {
    let schema = json!({"type":"object","properties":{
        "notes":{"type":"string","x-multiline":true},
        "range":{"type":"array","items":{"type":"integer","minimum":0,"maximum":20},
                 "minItems":2,"maxItems":2,"x-control":"range"}
    }});
    let mut app = configured(
        schema,
        json!({"notes":"A","range":[2,6]}),
        UiOptions::default(),
    );
    key(&mut app, KeyCode::Enter, KeyModifiers::SHIFT);
    key(&mut app, KeyCode::Char('B'), KeyModifiers::NONE);
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    key(&mut app, KeyCode::Down, KeyModifiers::SHIFT);
    assert!(!app.root_form_mut().focused_field().unwrap().dirty);
    key(&mut app, KeyCode::Right, KeyModifiers::NONE);
    assert!(app.root_form_mut().focused_field().unwrap().dirty);
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"notes":"A\nB","range":[2,7]})
    );
}

#[test]
fn host_receives_the_focused_document_value_and_nested_edits_survive_saving() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&calls);
    let options = options_with(&[
        host_binding("review", "Ctrl+G"),
        host_binding("reject", "Ctrl+B"),
        host_binding("panic", "Ctrl+U"),
    ])
    .with_host_command("host:review", move |pointer, value| {
        observed
            .lock()
            .unwrap()
            .push((pointer.to_owned(), value.cloned()));
        CommandOutcome::Replace(match pointer {
            "/flag" => json!(false),
            "/enabled" => json!(true),
            "/nullable" => Value::Null,
            "/num" => json!(7),
            _ => return CommandOutcome::Unchanged,
        })
    })
    .unwrap()
    .with_host_command("host:reject", |_, _| {
        CommandOutcome::Reject("Review denied".into())
    })
    .unwrap();
    let options = options
        .with_host_command("host:panic", |_, _| panic!("isolated test callback"))
        .unwrap();
    options.validate_commands().unwrap();
    let mut empty = configured(
        json!({"type":"object","properties":{}}),
        json!({}),
        options.clone(),
    );
    ctrl(&mut empty, 'g');
    assert!(screen(&mut empty, 120, 28).contains("host:review applies to a focused field"));
    let mut entries = configured(
        json!({"type":"object","properties":{"rows":{"type":"array","items":{
        "type":"object","properties":{"memo":{"type":"string"}}}}}}),
        json!({"rows":[{"memo":"keep"}]}),
        options.clone(),
    );
    ctrl(&mut entries, 'e');
    ctrl(&mut entries, 'g');
    assert!(screen(&mut entries, 120, 28).contains("host:review applies to a focused field"));
    assert!(calls.lock().unwrap().is_empty());

    let schema = json!({"type":"object","properties":{
        "flag":{"type":"boolean"}, "item":{"oneOf":[{"title":"Item","type":"object","properties":{"enabled":{"type":"boolean"}}},{"type":"string"}]},
        "nullable":{"type":["boolean","null"]}, "num":{"type":"number"}, "text":{"type":"string"}
    }});
    let mut app = configured(
        schema,
        json!({"item":{"enabled":false},"num":1,"text":"keep"}),
        options,
    );
    ctrl(&mut app, 'u');
    assert!(screen(&mut app, 120, 28).contains("host:panic panicked"));
    ctrl(&mut app, 'g');
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'e');
    ctrl(&mut app, 'g');
    ctrl(&mut app, 's');
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.overlay_depth(), 0);
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    ctrl(&mut app, 'g');
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    ctrl(&mut app, 'b');
    assert!(screen(&mut app, 120, 28).contains("Review denied"));
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    ctrl(&mut app, 's');
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"flag":false,"item":{"enabled":true},"nullable":null,"num":7.0,"text":"keep"})
    );
    assert_eq!(
        *calls.lock().unwrap(),
        [
            ("/flag".into(), None),
            ("/enabled".into(), Some(json!(false))),
            ("/nullable".into(), None),
            ("/nullable".into(), Some(Value::Null)),
            ("/num".into(), Some(json!(1))),
            ("/text".into(), Some(json!("keep")))
        ]
    );
}

#[test]
fn invalid_replacements_preserve_existing_data_and_an_unfinished_sibling_buffer() {
    let unfinished_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let calls = Arc::clone(&unfinished_calls);
    let options = options_with(&[host_binding("set", "Ctrl+G")])
        .with_host_command("host:set", move |pointer, _| {
            if pointer == "/number" {
                calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            CommandOutcome::Replace(match pointer {
                "/b" => json!("on"),
                "/count" => json!(99),
                "/precision" => json!(9_007_199_254_740_993_u64),
                _ => json!("changed"),
            })
        })
        .unwrap();
    let schema = json!({"type":"object","properties":{
        "a":{"type":"string"}, "b":{"type":"string"}, "count":{"type":"integer","maximum":9},
        "number":{"type":"number"},"precision":{"type":"number"},"title":{"type":"string"}
    }, "dependentRequired":{"a":["x"], "b":["y"]}});
    let mut app = configured(
        schema,
        json!({"a":"on","count":3,"precision":1,"title":"old"}),
        options,
    );
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    assert!(screen(&mut app, 110, 30).contains("required property"));
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    assert_eq!(
        app.root_form_mut()
            .focused_field()
            .unwrap()
            .current_value()
            .unwrap(),
        Some(json!(3))
    );
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    key(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    key(&mut app, KeyCode::Char('-'), KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    assert!(screen(&mut app, 120, 28).contains("before running host:set"));
    assert_eq!(
        unfinished_calls.load(std::sync::atomic::Ordering::Relaxed),
        0
    );
    assert_eq!(
        app.root_form_mut().focused_field().unwrap().display_value(),
        "-"
    );
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    assert_eq!(
        app.root_form_mut()
            .focused_field()
            .unwrap()
            .current_value()
            .unwrap(),
        Some(json!(1.0))
    );
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    ctrl(&mut app, 'g');
    assert_eq!(
        app.root_form_mut()
            .focused_field()
            .unwrap()
            .current_value()
            .unwrap(),
        Some(json!("changed"))
    );
    assert!(app.root_form_mut().try_build_value().is_err());
    key(&mut app, KeyCode::BackTab, KeyModifiers::SHIFT);
    key(&mut app, KeyCode::BackTab, KeyModifiers::SHIFT);
    assert_eq!(
        app.root_form_mut().focused_field().unwrap().display_value(),
        "-"
    );
}

#[test]
fn legacy_flat_bindings_keep_editor_escape_and_help_uses_only_executable_keys() {
    let mut bindings: Vec<Value> = serde_json::from_str(UiOptions::builtin_keymap_json()).unwrap();
    bindings.retain(|entry| entry["id"] != "overlay.close");
    for entry in &mut bindings {
        match entry["id"].as_str() {
            Some("status.reset") => entry["contexts"] = json!(["default", "overlay"]),
            Some("field.text.undo") => entry["dispatch"] = json!(false),
            Some("field.text.delete.backward") => {
                entry["action"] = json!({"kind":"none"});
                entry["dispatch"] = json!(false);
                entry["combos"] = json!(["Ctrl+B"]);
            }
            _ => {}
        }
    }
    bindings.push(
        json!({"id":"shadowed","description":"Shadowed shortcut","contexts":["default"],
                         "combos":["Ctrl+Shift+B"],"action":{"kind":"resetStatus"}}),
    );
    let options = UiOptions::default()
        .with_keymap_json(&serde_json::to_string(&bindings).unwrap())
        .unwrap();
    let schema = json!({"type":"object","properties":{"item":{"oneOf":[{"title":"Item","type":"object","properties":{"name":{"type":"string"}}},{"type":"string"}]}}});
    let mut app = configured(schema, json!({"item":{"name":"A"}}), options);
    ctrl(&mut app, 'e');
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.overlay_depth(), 0);
    ctrl(&mut app, 'e');
    let help = app.current_help_text().unwrap();
    assert!(help.contains("Ctrl+B -> Delete previous character"));
    assert!(!help.contains("Undo text edit"));
    assert!(!help.contains("Shadowed shortcut"));
    key(&mut app, KeyCode::Char('B'), KeyModifiers::NONE);
    key(&mut app, KeyCode::Backspace, KeyModifiers::NONE);
    ctrl(&mut app, 'z');
    assert_eq!(
        app.active_overlay()
            .unwrap()
            .form_state()
            .focused_field()
            .unwrap()
            .display_value(),
        "AB"
    );
    ctrl(&mut app, 'b');
    key(&mut app, KeyCode::Char('C'), KeyModifiers::NONE);
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.overlay_depth(), 1);
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.overlay_depth(), 0);
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"item":{"name":"A"}})
    );
}
