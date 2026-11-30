use crate::tests::tui::fixtures::{build_app, focus_field, open_overlay};
use crate::tui::app::App;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

fn overlay_schema(name: &str) -> Value {
    match name {
        "nested" => json!({
            "type": "object",
            "properties": {
                "service": {
                    "oneOf": [
                        {
                            "title": "http",
                            "type": "object",
                            "properties": {
                                "routes": {
                                    "type": "array",
                                    "default": [
                                        {"type": "standard", "path": "/"},
                                        {"type": "standard", "path": "/status"}
                                    ],
                                    "items": {
                                        "oneOf": [
                                            {
                                                "title": "Standard Route",
                                                "type": "object",
                                                "properties": {
                                                    "type": {
                                                        "type": "string",
                                                        "const": "standard"
                                                    },
                                                    "path": {"type": "string"}
                                                },
                                                "required": ["type", "path"]
                                            },
                                            {
                                                "title": "Regex Route",
                                                "type": "object",
                                                "properties": {
                                                    "type": {
                                                        "type": "string",
                                                        "const": "regex"
                                                    },
                                                    "pattern": {"type": "string"}
                                                },
                                                "required": ["type", "pattern"]
                                            }
                                        ]
                                    }
                                }
                            }
                        }
                    ]
                }
            }
        }),
        "key_value" => json!({
            "type": "object",
            "properties": {
                "headers": {
                    "type": "object",
                    "additionalProperties": {"type": "string"},
                    "default": {
                        "X-One": "1",
                        "X-Two": "2"
                    }
                }
            }
        }),
        "scalar_array" => json!({
            "type": "object",
            "properties": {
                "tags": {
                    "type": "array",
                    "default": ["a", "b"],
                    "items": {"type": "string"}
                }
            }
        }),
        "invalid_composite" => json!({
            "type": "object",
            "properties": {
                "service": {
                    "oneOf": [
                        {
                            "title": "http",
                            "type": "object",
                            "properties": {
                                "port": {"type": "integer"}
                            },
                            "required": ["port"]
                        }
                    ]
                }
            }
        }),
        _ => panic!("unknown overlay fixture {name}"),
    }
}

fn activate_service_variant(app: &mut App) {
    let form_state = app.root_form_mut();
    let field = form_state
        .field_mut_by_pointer("/service")
        .expect("service field present");
    field.apply_composite_selection(0, None);
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn esc_pops_only_top_overlay() {
    let mut app = build_app(overlay_schema("nested"));
    activate_service_variant(&mut app);
    open_overlay(&mut app);
    {
        let overlay_form = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("overlay form");
        focus_field(overlay_form, "/routes");
    }
    open_overlay(&mut app);
    assert_eq!(app.overlay_depth(), 2);

    app.handle_key(key(KeyCode::Esc, KeyModifiers::NONE))
        .expect("close overlay2");
    assert_eq!(app.overlay_depth(), 1, "esc closes only top overlay",);

    app.handle_key(key(KeyCode::Esc, KeyModifiers::NONE))
        .expect("close overlay1");
    assert_eq!(app.overlay_depth(), 0);
}

#[test]
fn ctrl_arrows_manage_entries_without_closing_overlay() {
    let mut app = build_app(overlay_schema("nested"));
    activate_service_variant(&mut app);
    open_overlay(&mut app);
    {
        let overlay_form = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("overlay form level1");
        focus_field(overlay_form, "/routes");
    }
    open_overlay(&mut app);
    assert_eq!(app.overlay_depth(), 2);
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(0)
    );

    app.handle_key(key(KeyCode::Right, KeyModifiers::CONTROL))
        .expect("ctrl+right");
    assert_eq!(app.overlay_depth(), 2);
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(1)
    );

    app.handle_key(key(KeyCode::Left, KeyModifiers::CONTROL))
        .expect("ctrl+left");
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(0)
    );

    app.handle_key(key(KeyCode::Left, KeyModifiers::CONTROL))
        .expect("ctrl+left boundary");
    assert_eq!(app.overlay_depth(), 2);
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(0)
    );

    app.handle_key(key(KeyCode::Down, KeyModifiers::CONTROL))
        .expect("ctrl+down reorder");
    assert_eq!(app.overlay_depth(), 2);
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(1),
        "entry should move to index 1 after reorder",
    );

    app.handle_key(key(KeyCode::Up, KeyModifiers::CONTROL))
        .expect("ctrl+up reorder back");
    assert_eq!(app.overlay_depth(), 2);
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(0)
    );
}

#[test]
fn entry_focus_respects_arrow_keys() {
    let mut app = build_app(overlay_schema("nested"));
    activate_service_variant(&mut app);
    open_overlay(&mut app);
    {
        let overlay_form = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("overlay form level1");
        focus_field(overlay_form, "/routes");
    }
    open_overlay(&mut app);
    assert_eq!(app.overlay_depth(), 2);
    assert_eq!(
        app.active_overlay().map(|e| !e.form_is_focused()),
        Some(true)
    );

    app.handle_key(key(KeyCode::Down, KeyModifiers::NONE))
        .expect("down from entry focus jumps into fields");
    assert_eq!(
        app.active_overlay().map(|e| !e.form_is_focused()),
        Some(false)
    );

    app.handle_key(key(KeyCode::Up, KeyModifiers::NONE))
        .expect("up from first field returns to entries");
    assert_eq!(
        app.active_overlay().map(|e| !e.form_is_focused()),
        Some(true)
    );
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(1),
        "up from first field should cycle to previous entry",
    );
}

#[test]
fn composite_overlay_uses_layout_nav_for_default_focus() {
    let mut app = build_app(overlay_schema("nested"));
    activate_service_variant(&mut app);

    // Focus the top-level /service field to open its composite overlay.
    {
        let form_state = app.root_form_mut();
        focus_field(form_state, "/service");
    }

    open_overlay(&mut app);
    assert_eq!(app.overlay_depth(), 1);

    let overlay_form = app
        .active_overlay_mut()
        .map(|overlay| overlay.form_state_mut())
        .expect("overlay form level1");

    // The overlay FormState should carry a LayoutNavModel derived from UiLayout.
    assert!(overlay_form.layout_nav().is_some());

    let pointer = overlay_form
        .focused_field()
        .map(|field| field.schema.pointer.clone())
        .unwrap_or_else(|| "<none>".to_string());

    // For the `service` variant schema, the first layout field is `/routes`.
    assert_eq!(pointer, "/routes");

    // layout-driven first-field focus should be idempotent and succeed.
    assert!(overlay_form.focus_first_field_with_layout());
    let pointer_after = overlay_form
        .focused_field()
        .map(|field| field.schema.pointer.clone())
        .unwrap_or_else(|| "<none>".to_string());
    assert_eq!(pointer_after, "/routes");
}

#[test]
fn scalar_array_overlay_opens_for_primitive_array_field() {
    let mut app = build_app(overlay_schema("scalar_array"));
    {
        let form_state = app.root_form_mut();
        focus_field(form_state, "/tags");
    }

    open_overlay(&mut app);

    assert_eq!(app.overlay_depth(), 1, "scalar array overlay should open");
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        Some(0),
        "first scalar array entry should be selected by default",
    );
}

#[test]
fn scalar_array_overlay_can_delete_all_entries_without_recreating_last() {
    let mut app = build_app(overlay_schema("scalar_array"));
    {
        let form_state = app.root_form_mut();
        focus_field(form_state, "/tags");
    }

    // Open scalar array overlay for /tags.
    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        1,
        "scalar array overlay should open before deletions",
    );

    fn tags_len(app: &mut App) -> usize {
        let form_state = app.root_form_mut();
        let field = form_state
            .field_mut_by_pointer("/tags")
            .expect("tags field present");
        field
            .composite_list_panel()
            .map(|(entries, _selected)| entries.len())
            .unwrap_or(0)
    }

    assert_eq!(tags_len(&mut app), 2, "default tags array has two entries");

    // First Ctrl+D: remove one entry; overlay should remain open.
    app.handle_key(key(KeyCode::Char('d'), KeyModifiers::CONTROL))
        .expect("first Ctrl+D in scalar array overlay");
    assert_eq!(
        app.overlay_depth(),
        1,
        "overlay should stay open while scalar array is non-empty",
    );
    assert_eq!(
        tags_len(&mut app),
        1,
        "one entry should remain after first deletion",
    );

    // Second Ctrl+D: remove last entry; overlay should close and list become empty.
    app.handle_key(key(KeyCode::Char('d'), KeyModifiers::CONTROL))
        .expect("second Ctrl+D in scalar array overlay");
    assert_eq!(
        app.overlay_depth(),
        0,
        "deleting the last entry should close the scalar array overlay instead of reopening it",
    );
    assert_eq!(
        tags_len(&mut app),
        0,
        "scalar array field should be truly empty after deleting the last entry",
    );
}

#[test]
fn nested_list_overlay_deleting_all_entries_returns_to_parent_overlay() {
    let mut app = build_app(overlay_schema("nested"));
    activate_service_variant(&mut app);

    // Open overlay1 for the `service` composite field.
    open_overlay(&mut app);
    {
        let overlay_form = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("overlay form level1");
        focus_field(overlay_form, "/routes");
    }

    // Open overlay2 for the `routes` list.
    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        2,
        "expected nested list overlay depth to be 2 before deletions",
    );

    // First deletion: list still has entries, so list overlay should stay at depth 2.
    app.handle_key(key(KeyCode::Char('d'), KeyModifiers::CONTROL))
        .expect("Ctrl+D to delete first route entry");
    assert_eq!(
        app.overlay_depth(),
        2,
        "list overlay should remain open while composite list still has entries",
    );

    // Second deletion: removing last entry should close only the list overlay and
    // return to the parent (service) overlay at depth 1, without reopening a new
    // list overlay with an auto-created entry.
    app.handle_key(key(KeyCode::Char('d'), KeyModifiers::CONTROL))
        .expect("Ctrl+D to delete last route entry");
    assert_eq!(
        app.overlay_depth(),
        1,
        "after deleting the last list entry, control should return to the parent overlay",
    );
    assert_eq!(
        app.active_overlay().and_then(|e| e.entry_tabs_selected()),
        None,
        "no list entry should be selected once the list is empty",
    );
}

#[test]
fn key_value_overlay_can_delete_all_entries_without_recreating_last() {
    let mut app = build_app(overlay_schema("key_value"));
    {
        let form_state = app.root_form_mut();
        focus_field(form_state, "/headers");
    }

    // Open key/value overlay for /headers.
    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        1,
        "key/value overlay should open before deletions",
    );

    fn headers_len(app: &mut App) -> usize {
        let form_state = app.root_form_mut();
        let field = form_state
            .field_mut_by_pointer("/headers")
            .expect("headers field present");
        field
            .composite_list_panel()
            .map(|(entries, _selected)| entries.len())
            .unwrap_or(0)
    }

    assert_eq!(
        headers_len(&mut app),
        2,
        "default headers map should expose two entries in the collection panel",
    );

    // First Ctrl+D: remove one entry; overlay should remain open.
    app.handle_key(key(KeyCode::Char('d'), KeyModifiers::CONTROL))
        .expect("first Ctrl+D in key/value overlay");
    assert_eq!(
        app.overlay_depth(),
        1,
        "overlay should stay open while key/value map still has entries",
    );
    assert_eq!(
        headers_len(&mut app),
        1,
        "one entry should remain after first deletion",
    );

    // Second Ctrl+D: remove last entry; overlay should close and map become empty.
    app.handle_key(key(KeyCode::Char('d'), KeyModifiers::CONTROL))
        .expect("second Ctrl+D in key/value overlay");
    assert_eq!(
        app.overlay_depth(),
        0,
        "deleting the last entry should close the key/value overlay instead of reopening it",
    );
    assert_eq!(
        headers_len(&mut app),
        0,
        "key/value field should be truly empty after deleting the last entry",
    );
}

#[test]
fn save_overlay_stack_rejects_invalid_composite_payloads() {
    let mut app = build_app(overlay_schema("invalid_composite"));
    activate_service_variant(&mut app);

    {
        let form_state = app.root_form_mut();
        focus_field(form_state, "/service");
    }
    let before = app
        .root_form_mut()
        .field_by_pointer("/service")
        .expect("service field")
        .current_value()
        .expect("service value before save");

    open_overlay(&mut app);
    {
        let overlay_form = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("service overlay form");
        let field = overlay_form
            .field_mut_by_pointer("/port")
            .expect("port field");
        field.seed_value(&json!("oops"));
        field.after_edit();
    }

    assert!(
        !app.save_overlay_stack_to_root(),
        "invalid composite overlay should not be committed to the host form"
    );
    assert_eq!(app.overlay_depth(), 1);

    let after = app
        .root_form_mut()
        .field_by_pointer("/service")
        .expect("service field")
        .current_value()
        .expect("service value after rejected save");
    assert_eq!(after, before);
}
