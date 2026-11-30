use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::json;

use crate::tests::tui::fixtures::{build_app, screen};
use crate::tui::app::App;

fn press(app: &mut App, key: KeyCode, modifiers: KeyModifiers) {
    app.handle_key(KeyEvent::new(key, modifiers)).unwrap();
}

#[test]
fn reading_two_option_figures_returns_to_the_pending_selection_before_applying_it() {
    let source = (0..55)
        .map(|index| format!("paragraph {index:03}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut app = build_app(json!({
        "type":"object","properties":{"choice":{
            "type":"string","enum":["old","new"],"default":"old",
            "x-options":[{"label":"First option"},{"label":"Second option","description":"Second figure",
                "content":{"type":"markdown","source":source}}]
        }}
    }));
    let ctrl = KeyModifiers::CONTROL;
    let plain = KeyModifiers::NONE;
    press(&mut app, KeyCode::Enter, plain);
    press(&mut app, KeyCode::Down, plain);
    press(&mut app, KeyCode::Char('p'), ctrl);
    let start = screen(&mut app, 100, 20);
    assert!(start.contains("1/2") && start.contains("paragraph 000"));
    press(&mut app, KeyCode::End, plain);
    assert!(screen(&mut app, 100, 20).contains("paragraph 054"));
    press(&mut app, KeyCode::Char('s'), plain);
    assert!(screen(&mut app, 100, 20).contains("paragraph 054"));
    press(&mut app, KeyCode::Char('s'), plain);
    assert!(screen(&mut app, 100, 20).contains("paragraph 054"));

    // Growing the covered viewer makes every paragraph fit. Shrink back before
    // closing Help: only a viewer that received both sizes will return to the top.
    press(&mut app, KeyCode::Char('?'), plain);
    assert!(screen(&mut app, 100, 84).contains("Shortcuts"));
    assert!(screen(&mut app, 100, 20).contains("Shortcuts"));
    press(&mut app, KeyCode::Esc, plain);
    let restored = screen(&mut app, 100, 20);
    assert!(restored.contains("paragraph 000") && !restored.contains("paragraph 054"));

    press(&mut app, KeyCode::Char('n'), plain);
    let next = screen(&mut app, 100, 20);
    assert!(next.contains("2/2") && next.contains("Second figure"));
    press(&mut app, KeyCode::Char('?'), plain);
    assert!(screen(&mut app, 110, 40).contains("Close content viewer"));
    press(&mut app, KeyCode::Esc, plain);
    assert!(screen(&mut app, 100, 20).contains("2/2"));
    press(&mut app, KeyCode::Char('p'), plain);
    assert!(screen(&mut app, 100, 20).contains("paragraph 000"));
    press(&mut app, KeyCode::Esc, plain);
    assert!(screen(&mut app, 100, 20).contains("Second option"));
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"choice":"old"})
    );
    press(&mut app, KeyCode::Enter, plain);
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"choice":"new"})
    );
}

#[test]
fn a_controller_reveals_its_editor_and_validation_accepts_the_repaired_document() {
    let mut app = build_app(json!({
        "type":"object","required":["details"],"properties":{
            "enabled":{"type":"boolean","default":false},
            "details":{"title":"Conditional notes","type":"string","minLength":3,"default":"",
                "x-visible-when":{"field":"enabled","op":"equals","value":true}}
        }
    }));
    let plain = KeyModifiers::NONE;
    assert!(!screen(&mut app, 100, 30).contains("Conditional notes"));
    assert!(
        app.current_help_text()
            .unwrap()
            .contains("Space/Left/Right -> Toggle boolean value")
    );
    press(&mut app, KeyCode::Char(' '), plain);
    assert!(screen(&mut app, 100, 30).contains("Conditional notes"));
    press(&mut app, KeyCode::Char('s'), KeyModifiers::CONTROL);
    assert!(screen(&mut app, 100, 30).contains("shorter than"));
    press(&mut app, KeyCode::Tab, plain);
    for c in "usable".chars() {
        press(&mut app, KeyCode::Char(c), plain);
    }
    press(&mut app, KeyCode::Char('s'), KeyModifiers::CONTROL);
    assert!(screen(&mut app, 100, 30).contains("Configuration saved"));
    assert_eq!(
        app.root_form_mut().try_build_value().unwrap(),
        json!({"enabled":true,"details":"usable"})
    );
}
