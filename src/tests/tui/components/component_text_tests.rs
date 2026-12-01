use crate::{tests::tui::fixtures::build_app, tui::app::App};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::json;

fn press(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    app.handle_key(KeyEvent::new(code, modifiers)).unwrap();
}

fn display(app: &mut App) -> String {
    app.root_form_mut().focused_field().unwrap().display_value()
}

#[test]
fn numeric_fields_step_and_accept_only_their_own_number_syntax() {
    use KeyCode::*;
    let plain = KeyModifiers::NONE;
    let mut app = build_app(json!({"type":"object","properties":{
        "count":{"type":"integer"},"ratio":{"type":"number"}
    }}));
    for _ in display(&mut app).chars() {
        press(&mut app, Backspace, plain);
    }
    press(&mut app, Char('a'), KeyModifiers::CONTROL);
    assert_eq!(display(&mut app), "");
    press(&mut app, Right, plain);
    assert_eq!(display(&mut app), "1");
    press(&mut app, Left, plain);
    assert_eq!(display(&mut app), "0");
    press(&mut app, Backspace, plain);
    for ch in "1.ex".chars() {
        press(&mut app, Char(ch), plain);
        assert_eq!(display(&mut app), "1");
    }

    press(&mut app, Tab, plain);
    for _ in display(&mut app).chars() {
        press(&mut app, Backspace, plain);
    }
    press(&mut app, Char('r'), plain);
    assert_eq!(display(&mut app), "");
    let mut prefix = String::new();
    for ch in "-1.2e-3".chars() {
        press(&mut app, Char(ch), plain);
        prefix.push(ch);
        assert_eq!(display(&mut app), prefix);
    }
    press(&mut app, Char('s'), plain);
    assert_eq!(display(&mut app), "-1.2e-3");
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"count":1,"ratio":-0.0012})
    );
}

#[test]
fn text_cursor_deletion_and_history_follow_the_focused_editor() {
    use KeyCode::*;
    let plain = KeyModifiers::NONE;
    let ctrl = KeyModifiers::CONTROL;
    let mut app = build_app(
        json!({"type":"object","properties":{"name":{"type":"string","default":"alpha beta"}}}),
    );
    press(&mut app, Left, plain);
    press(&mut app, Left, plain);
    for (key, modifiers, expected) in [
        (Char('X'), KeyModifiers::SHIFT, "alpha beXta"),
        (Delete, plain, "alpha beXa"),
        (Backspace, plain, "alpha bea"),
        (Char('z'), ctrl, "alpha beXa"),
        (Char('y'), ctrl, "alpha bea"),
        (Char('z'), ctrl, "alpha beXa"),
        (Char('z'), ctrl, "alpha beXta"),
        (Char('z'), ctrl, "alpha beta"),
        (End, plain, "alpha beta"),
        (Char('w'), ctrl, "alpha "),
        (Char('z'), ctrl, "alpha beta"),
    ] {
        press(&mut app, key, modifiers);
        assert_eq!(display(&mut app), expected);
    }
}

#[test]
fn arrows_toggle_the_focused_boolean_and_cycle_enum_values() {
    use KeyCode::*;
    let plain = KeyModifiers::NONE;
    let mut app = build_app(json!({"type":"object","properties":{
        "flag":{"type":"boolean","default":false}, "mode":{"type":"string","enum":["alpha","beta","gamma"],"default":"alpha"}
    }}));
    let boolean = |app: &mut App| {
        app.root_form_mut()
            .focused_field()
            .unwrap()
            .current_value()
            .unwrap()
    };
    assert_eq!(boolean(&mut app), Some(json!(false)));
    press(&mut app, Right, plain);
    assert_eq!(boolean(&mut app), Some(json!(true)));
    press(&mut app, Left, plain);
    assert_eq!(boolean(&mut app), Some(json!(false)));
    press(&mut app, Tab, plain);
    assert_eq!(display(&mut app), "alpha");
    press(&mut app, Right, plain);
    assert_eq!(display(&mut app), "beta");
    press(&mut app, Left, plain);
    assert_eq!(display(&mut app), "alpha");
}
