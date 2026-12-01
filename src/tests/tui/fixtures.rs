use crate::{
    tui::{
        app::{App, UiOptions},
        model::form_schema_from_ui_ast,
        state::FormState,
    },
    ui_ast::build_ui_ast,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use serde_json::{Value, json};

pub(super) const MATRIX_SCHEMA_PTR: &str = "/properties/level1/properties/level2/properties/config/oneOf/1/properties/settings/properties/level3/properties/level4/properties/matrix";

pub(super) fn wrapped_example_fragment(pointer: &str, name: &str) -> Value {
    let source: Value =
        serde_json::from_str(include_str!("../../../examples/ultra-complex.schema.json")).unwrap();
    let mut schema =
        json!({"type":"object", "properties":{name: source.pointer(pointer).unwrap()}});
    if let Some(definitions) = source.get("definitions").or_else(|| source.get("$defs")) {
        schema["definitions"] = definitions.clone();
    }
    schema
}

pub(super) fn runtime_form_state(schema: &Value) -> FormState {
    let ast = build_ui_ast(schema).expect("UI AST");
    FormState::from_schema(&form_schema_from_ui_ast(&ast))
}

pub(super) fn build_app(schema: Value) -> App {
    App::new(
        runtime_form_state(&schema),
        jsonschema::validator_for(&schema).unwrap(),
        UiOptions::default(),
    )
}

pub(super) fn open_overlay(app: &mut App) {
    // Collection editors first focus the entry tab, then its fields.
    if app
        .active_overlay()
        .is_some_and(|editor| !editor.form_is_focused())
    {
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    }
    app.handle_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL))
        .unwrap();
}

pub(super) fn screen(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    app.prepare_frame(ratatui::layout::Rect::new(0, 0, width, height));
    terminal.draw(|frame| app.draw(frame)).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn focus_field(state: &mut FormState, pointer: &str) {
    for (root_idx, root) in state.roots.iter().enumerate() {
        for (section_idx, section) in root.sections.iter().enumerate() {
            if let Some(field_idx) = section.fields.iter().position(|field| {
                field.schema.pointer == pointer || field.schema.pointer.ends_with(pointer)
            }) {
                state.set_root_index(root_idx);
                state.set_section_index(section_idx);
                state.set_field_index(field_idx);
                return;
            }
        }
    }
    let mut available = Vec::new();
    for root in &state.roots {
        for section in &root.sections {
            for field in &section.fields {
                available.push(field.schema.pointer.clone());
            }
        }
    }
    panic!("field {pointer} not found; available: {available:?}");
}

pub(super) fn composite_list_schema() -> Value {
    json!({"type":"array","title":"Deep Items","items":{"anyOf":[
        {"type":"object","title":"Target object","properties":{"url":{"type":"string"}}},
        {"type":"string","title":"String entry"},
        {"type":"integer","title":"Integer entry"}
    ]}})
}
