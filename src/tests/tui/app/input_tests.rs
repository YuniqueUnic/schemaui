use crate::tui::app::{
    commands::Command,
    keymap::{self, KeymapContext},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn root_navigation_and_modal_shortcuts_resolve_in_their_active_context() {
    use Command::*;
    use KeyCode::*;
    use KeymapContext as C;
    let store = keymap::default_store();
    let ctrl = KeyModifiers::CONTROL;
    let plain = KeyModifiers::NONE;
    for (event, context, expected) in [
        (key(Char('j'), ctrl), C::Default, RootStep { delta: -1 }),
        (key(Char('l'), ctrl), C::Default, RootStep { delta: 1 }),
        (key(Tab, ctrl), C::Default, SectionStep { delta: 1 }),
        (
            key(Tab, ctrl | KeyModifiers::SHIFT),
            C::Default,
            SectionStep { delta: -1 },
        ),
        (key(BackTab, ctrl), C::Default, SectionStep { delta: -1 }),
        (
            key(BackTab, KeyModifiers::SHIFT),
            C::Default,
            FieldStep { delta: -1 },
        ),
        (
            key(Tab, KeyModifiers::SHIFT),
            C::Default,
            FieldStep { delta: -1 },
        ),
        (key(Esc, plain), C::Default, ResetStatus),
        (key(Esc, plain), C::Help, HelpClose),
        (key(Esc, plain), C::Popup, PopupClose),
        (key(Char(' '), plain), C::Popup, PopupToggle),
    ] {
        assert_eq!(store.command(&event, &[context]), Some(&expected));
    }
    for event in [
        key(Left, plain),
        key(Char(' '), plain),
        key(Backspace, plain),
        key(Char('w'), ctrl),
    ] {
        assert_eq!(store.command(&event, &[C::Default]), None);
    }
}

#[test]
fn default_keymap_exposes_field_local_edit_help_contexts() {
    let store = keymap::default_store();

    let text_help = store
        .help_text(KeymapContext::TextInput)
        .expect("text input help");
    assert!(text_help.contains("Left -> Move cursor left"));
    assert!(text_help.contains("Right -> Move cursor right"));
    assert!(text_help.contains("Ctrl+W -> Delete previous word"));
    assert!(text_help.contains("Ctrl+Z -> Undo text edit"));
    assert!(text_help.contains("Ctrl+Y -> Redo text edit"));

    let numeric_help = store
        .help_text(KeymapContext::NumericInput)
        .expect("numeric input help");
    assert!(numeric_help.contains("Left -> Step value down"));
    assert!(numeric_help.contains("Right -> Step value up"));
    assert!(numeric_help.contains("Shift+Left -> Fast step value down"));
    assert!(numeric_help.contains("Shift+Right -> Fast step value up"));
    assert!(numeric_help.contains("Ctrl+Z -> Undo numeric edit"));
    assert!(numeric_help.contains("Ctrl+Y -> Redo numeric edit"));

    let boolean_help = store
        .help_text(KeymapContext::BooleanInput)
        .expect("boolean input help");
    assert!(boolean_help.contains("Space/Left/Right -> Toggle boolean value"));

    let enum_help = store
        .help_text(KeymapContext::EnumInput)
        .expect("enum input help");
    assert!(enum_help.contains("Up/Left -> Previous enum option"));
    assert!(enum_help.contains("Down/Right -> Next enum option"));

    let composite_help = store
        .help_text(KeymapContext::CompositeInput)
        .expect("composite input help");
    assert!(composite_help.contains("Left -> Previous composite variant"));
    assert!(composite_help.contains("Right -> Next composite variant"));

    let array_help = store
        .help_text(KeymapContext::ArrayBufferInput)
        .expect("array buffer input help");
    assert!(array_help.contains("Backspace -> Delete previous array buffer character"));
    assert!(array_help.contains("Delete -> Clear array buffer"));
}

#[test]
fn custom_keymap_rejects_duplicate_ids() {
    let raw = r#"
[
  {
    "id": "duplicate",
    "description": "First",
    "descriptionZh": "第一个",
    "contexts": ["default"],
    "action": { "kind": "none" },
    "combos": ["x"]
  },
  {
    "id": "duplicate",
    "description": "Second",
    "descriptionZh": "第二个",
    "contexts": ["default"],
    "action": { "kind": "none" },
    "combos": ["y"]
  }
]
"#;

    let error = keymap::KeymapStore::from_json(raw).expect_err("duplicate id should fail");
    assert!(
        error
            .to_string()
            .contains("duplicate keymap entry id duplicate"),
        "unexpected error: {error}"
    );
}

#[test]
fn released_flat_rows_resolve_by_id_and_context() {
    use crate::tui::app::commands::FieldCommand;
    use KeyCode::*;
    use KeymapContext as C;
    let rows = serde_json::json!([
        {"id":"field.text.delete.backward","description":"Legacy erase","contexts":["text"],
         "combos":["Ctrl+B"],"dispatch":false,"action":{"kind":"none"}},
        {"id":"field.text.undo","description":"Disabled undo","contexts":["text"],
         "combos":["Ctrl+Z"],"dispatch":false,"action":{"kind":"field","edit":"undo"}},
        {"id":"field.boolean.toggle","description":"Reset checkbox","contexts":["boolean"],
         "combos":["Space"],"action":{"kind":"resetStatus"}},
        {"id":"status.reset","description":"Reset","contexts":["default","overlay"],
         "combos":["Esc","Ctrl+X"],"action":{"kind":"resetStatus"}},
        {"id":"new-numeric-step","description":"Adjust","contexts":["numeric"],"combos":["Ctrl+R"],
         "action":{"kind":"field","edit":"increment"}},
        {"id":"custom.note","description":"Read the host guide","contexts":["text"],
         "combos":["Alt+G"],"dispatch":false,"action":{"kind":"none"}}
    ]);
    let map = keymap::KeymapStore::from_json(&rows.to_string()).unwrap();
    let plain = KeyModifiers::NONE;
    let ctrl = KeyModifiers::CONTROL;
    let cases = [
        (
            C::TextInput,
            key(Char('b'), ctrl),
            Some(Command::Field {
                edit: FieldCommand::Backspace,
            }),
        ),
        (C::TextInput, key(Backspace, plain), None),
        (C::TextInput, key(Char('z'), ctrl), None),
        (C::TextInput, key(Char('g'), KeyModifiers::ALT), None),
        (
            C::NumericInput,
            key(Char('r'), ctrl),
            Some(Command::Field {
                edit: FieldCommand::Increment,
            }),
        ),
        (C::NumericInput, key(Right, plain), None),
        (
            C::RangeInput,
            key(Right, plain),
            Some(Command::Field {
                edit: FieldCommand::Increment,
            }),
        ),
        (
            C::BooleanInput,
            key(Char(' '), plain),
            Some(Command::ResetStatus),
        ),
        (C::BooleanInput, key(Right, plain), None),
        (C::Overlay, key(Esc, plain), Some(Command::OverlayClose)),
        (C::Overlay, key(Char('x'), ctrl), Some(Command::ResetStatus)),
        (C::Default, key(Esc, plain), Some(Command::ResetStatus)),
        (C::Default, key(Char('s'), ctrl), None),
    ];
    for (context, event, expected) in cases {
        assert_eq!(
            map.command(&event, &[context]),
            expected.as_ref(),
            "{context:?} {event:?}"
        );
    }
    let help = map.help_text(C::TextInput).unwrap();
    assert!(help.contains("Ctrl+B -> Legacy erase"));
    assert!(help.contains("Alt+G -> Read the host guide"));
    assert!(!help.contains("Disabled undo"));
}
