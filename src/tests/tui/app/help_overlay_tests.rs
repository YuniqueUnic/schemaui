use crate::tests::tui::fixtures::{build_app, screen};
use crate::tui::app::App;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use serde_json::{Value, json};

fn open_help(app: &mut App) {
    app.handle_key(key(KeyCode::Char('h'), KeyModifiers::CONTROL))
        .unwrap();
}

struct HelpScreen {
    total_shortcuts: usize,
    visible_shortcuts: usize,
    shortcut_offset: usize,
    total_errors: usize,
    visible_errors: usize,
    current_page: usize,
    total_pages: usize,
    summary: String,
}

fn numbers_after(text: &str, marker: &str) -> Vec<usize> {
    let tail = text.split_once(marker).expect(marker).1;
    let value: String = tail
        .chars()
        .take_while(|c| c.is_ascii_digit() || " -/".contains(*c))
        .collect();
    value
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|v| v.parse().ok())
        .collect()
}

fn help_screen(app: &mut App, viewport: Rect) -> HelpScreen {
    let text = screen(app, viewport.width, viewport.height);
    let total_shortcuts = numbers_after(&text, "Shortcuts ")[0];
    let total_errors = numbers_after(&text, "errors ")[0];
    let pages = numbers_after(&text, "error page ");
    let (shortcut_offset, visible_shortcuts) = match text.find("┌Shortcuts ") {
        Some(start) => {
            let range = numbers_after(&text[start..], "┌Shortcuts ");
            (range[0] - 1, range[1] - range[0] + 1)
        }
        None => (0, total_shortcuts),
    };
    let visible_errors = if total_errors == 0 {
        0
    } else {
        let range = numbers_after(&text, "┌Errors ");
        range[1] - range[0] + 1
    };
    HelpScreen {
        total_shortcuts,
        visible_shortcuts,
        shortcut_offset,
        total_errors,
        visible_errors,
        current_page: pages[0],
        total_pages: pages[1],
        summary: text,
    }
}

fn required_string_object(field_count: usize) -> Value {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();
    for idx in 0..field_count {
        let name = format!("field_{idx}");
        properties.insert(
            name.clone(),
            json!({
                "type": "string",
                "minLength": 1
            }),
        );
        required.push(Value::String(name));
    }

    json!({
        "type": "object",
        "properties": properties,
        "required": required
    })
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn help_overlay_keeps_shortcuts_visible_when_no_errors_exist() {
    let schema = json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"}
        }
    });
    let mut app = build_app(schema);

    let viewport = Rect::new(0, 0, 140, 18);
    open_help(&mut app);
    let snapshot = help_screen(&mut app, viewport);

    assert!(
        snapshot.total_shortcuts >= 10,
        "shortcut table should stay dense and visible"
    );
    assert_eq!(
        snapshot.visible_errors, 0,
        "error page should be empty when form is valid"
    );
    assert_eq!(snapshot.total_errors, 0, "total errors should be zero");
    assert_eq!(snapshot.current_page, 1);
    assert_eq!(snapshot.total_pages, 1);
    assert!(
        snapshot.summary.contains("only the error list paginates"),
        "summary should explain that shortcuts remain visible while only errors page"
    );
}

#[test]
fn help_overlay_paginates_errors_without_hiding_shortcuts() {
    let schema = required_string_object(12);
    let mut app = build_app(schema);
    let viewport = Rect::new(0, 0, 140, 18);

    app.handle_key(key(KeyCode::Char('s'), KeyModifiers::CONTROL))
        .expect("trigger validation");
    open_help(&mut app);

    let first_page = help_screen(&mut app, viewport);
    assert!(
        first_page.total_shortcuts >= 10,
        "shortcuts should stay visible on every page"
    );
    assert!(
        first_page.visible_errors > 0 && first_page.visible_errors < 12,
        "first page should show a non-empty error slice rather than the whole list"
    );
    assert_eq!(
        first_page.total_errors, 12,
        "all errors should still be counted"
    );
    assert_eq!(first_page.current_page, 1);
    assert_eq!(first_page.total_pages, 2);

    app.handle_key(key(KeyCode::Tab, KeyModifiers::NONE))
        .expect("next help page");
    let second_page = help_screen(&mut app, viewport);
    assert_eq!(
        second_page.total_shortcuts, first_page.total_shortcuts,
        "shortcut count should not change"
    );
    assert_eq!(
        second_page.visible_errors,
        12 - first_page.visible_errors,
        "second page should show the remaining errors"
    );
    assert_eq!(second_page.total_errors, 12);
    assert_eq!(second_page.current_page, 2);
    assert_eq!(second_page.total_pages, 2);
}

#[test]
fn help_overlay_error_page_size_tracks_terminal_height() {
    let schema = required_string_object(24);
    let short_viewport = Rect::new(0, 0, 140, 16);
    let tall_viewport = Rect::new(0, 0, 140, 28);

    let mut short_app = build_app(schema.clone());
    short_app
        .handle_key(key(KeyCode::Char('s'), KeyModifiers::CONTROL))
        .expect("trigger validation");
    open_help(&mut short_app);
    let short_page = help_screen(&mut short_app, short_viewport);

    let mut tall_app = build_app(schema);
    tall_app
        .handle_key(key(KeyCode::Char('s'), KeyModifiers::CONTROL))
        .expect("trigger validation");
    open_help(&mut tall_app);
    let tall_page = help_screen(&mut tall_app, tall_viewport);

    assert_eq!(short_page.total_errors, 24);
    assert_eq!(tall_page.total_errors, 24);
    assert!(
        short_page.visible_errors < tall_page.visible_errors,
        "taller terminal should fit more errors per page"
    );
    assert!(
        short_page.total_pages > tall_page.total_pages,
        "taller terminal should require fewer pages"
    );
}

#[test]
fn help_overlay_shortcuts_can_scroll_on_short_terminals() {
    let schema = json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"}
        }
    });
    let mut app = build_app(schema);
    let viewport = Rect::new(0, 0, 140, 14);

    open_help(&mut app);
    let before = help_screen(&mut app, viewport);
    assert!(
        before.visible_shortcuts < before.total_shortcuts,
        "short terminal should clip the shortcut table and require scrolling"
    );
    assert_eq!(before.shortcut_offset, 0);

    app.handle_key(key(KeyCode::Down, KeyModifiers::NONE))
        .expect("scroll help shortcuts down");
    let after = help_screen(&mut app, viewport);
    assert_eq!(after.shortcut_offset, 1);
    assert_eq!(after.visible_shortcuts, before.visible_shortcuts);
    assert_eq!(after.total_shortcuts, before.total_shortcuts);
}

#[test]
fn footer_help_includes_string_edit_shortcuts_for_string_fields() {
    let schema = json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"}
        }
    });
    let app = build_app(schema);

    let help = app.current_help_text().expect("string help");
    assert!(help.contains("Tab/Down -> Next field"));
    assert!(help.contains("Left -> Move cursor left"));
    assert!(help.contains("Right -> Move cursor right"));
    assert!(help.contains("Ctrl+W -> Delete previous word"));
}

#[test]
fn footer_help_includes_numeric_shortcuts_for_number_fields() {
    let schema = json!({
        "type": "object",
        "properties": {
            "threshold": {"type": "number"}
        }
    });
    let app = build_app(schema);

    let help = app.current_help_text().expect("numeric help");
    assert!(help.contains("Tab/Down -> Next field"));
    assert!(help.contains("Left -> Step value down"));
    assert!(help.contains("Right -> Step value up"));
    assert!(help.contains("Shift+Left -> Fast step value down"));
    assert!(help.contains("Shift+Right -> Fast step value up"));
}

#[test]
fn footer_help_includes_boolean_shortcuts_for_boolean_fields() {
    let schema = json!({
        "type": "object",
        "properties": {
            "enabled": {"type": "boolean"}
        }
    });
    let app = build_app(schema);

    let help = app.current_help_text().expect("boolean help");
    assert!(help.contains("Tab/Down -> Next field"));
    assert!(help.contains("Space/Left/Right -> Toggle boolean value"));
}

#[test]
fn footer_help_includes_enum_shortcuts_for_enum_fields() {
    let schema = json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["alpha", "beta"]}
        }
    });
    let mut app = build_app(schema);

    let help = app.current_help_text().expect("enum help");
    assert!(help.contains("Tab -> Next field"));
    assert!(!help.contains("Tab/Down -> Next field"));
    assert!(help.contains("Up/Left -> Previous enum option"));
    assert!(help.contains("Down/Right -> Next enum option"));
    app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    let field = app.root_form_mut().focused_field().unwrap();
    assert_eq!(field.schema.pointer, "/mode");
    assert_eq!(field.current_value().unwrap(), Some(json!("beta")));
}

#[test]
fn popup_help_uses_popup_keymap_context() {
    let schema = json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["alpha", "beta"]}
        }
    });
    let mut app = build_app(schema);

    app.handle_key(key(KeyCode::Enter, KeyModifiers::NONE))
        .expect("open enum popup");
    let help = app.current_help_text().expect("popup help");
    assert!(help.contains("Esc -> Close popup"));
    assert!(help.contains("Up -> Select previous popup option"));
    assert!(help.contains("Down -> Select next popup option"));
    assert!(help.contains("Enter -> Apply popup selection"));
}

#[test]
fn help_overlay_error_column_supports_horizontal_scroll_with_h_and_l() {
    let schema = json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"}
        }
    });
    let mut app = build_app(schema);
    let long_message = "this validation error is intentionally long so horizontal scrolling can reveal the hidden tail of the message in the help overlay";
    assert!(
        app.root_form_mut()
            .set_error("/name", long_message.to_string()),
        "expected test field to exist"
    );

    open_help(&mut app);
    let before = screen(&mut app, 72, 26);
    assert!(before.contains("this validation error"));
    app.handle_key(key(KeyCode::Char('l'), KeyModifiers::NONE))
        .unwrap();
    let after = screen(&mut app, 72, 26);
    assert!(after.contains("his validation error"));
    assert!(!after.contains("this validation error"));
    app.handle_key(key(KeyCode::Char('h'), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(screen(&mut app, 72, 26), before);
}
