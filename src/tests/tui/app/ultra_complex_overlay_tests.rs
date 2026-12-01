use crate::{
    tests::tui::fixtures::{
        MATRIX_SCHEMA_PTR, build_app, focus_field, open_overlay, wrapped_example_fragment,
    },
    tui::model::FieldKind,
};
use serde_json::{Value, json};
const TREE_NODE_SCHEMA_PTR: &str = "/definitions/treeNode";
const RECURSIVE_CHILDREN_PTR: &str = "/recursiveTree/children";
const MATRIX_PTR: &str = "/matrix";

#[test]
fn ultra_complex_recursive_tree_children_overlay_supports_nested_depth() {
    let mut app = build_app(wrapped_example_fragment(
        TREE_NODE_SCHEMA_PTR,
        "recursiveTree",
    ));

    {
        let form_state = app.root_form_mut();
        focus_field(form_state, RECURSIVE_CHILDREN_PTR);
        assert!(
            form_state
                .focused_field_mut()
                .unwrap()
                .composite_list_add_entry()
        );
    }
    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        1,
        "recursiveTree.children should open its first node editor"
    );

    app.handle_key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        crossterm::event::KeyModifiers::NONE,
    ))
    .expect("enter the first node's fields before choosing children");
    {
        let overlay = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("first overlay form");
        assert!(overlay.field_by_pointer("/name").is_some());
        assert!(overlay.field_by_pointer("/children").is_some());
        let name = overlay.field_mut_by_pointer("/name").expect("name field");
        name.seed_value(&json!("child-1"));
        name.after_edit();
        focus_field(overlay, "/children");
        assert!(
            overlay
                .focused_field_mut()
                .unwrap()
                .composite_list_add_entry()
        );
    }

    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        2,
        "recursive child nodes should open nested overlays instead of staying inert"
    );

    {
        let overlay = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("nested overlay form");
        assert!(overlay.field_by_pointer("/name").is_some());
        let name = overlay
            .field_mut_by_pointer("/name")
            .expect("grandchild name");
        name.seed_value(&json!("grandchild-1"));
        name.after_edit();
    }

    assert!(
        app.save_overlay_stack_to_root(),
        "nested recursive overlays should commit back to the root form"
    );

    let current = app
        .root_form_mut()
        .field_by_pointer(RECURSIVE_CHILDREN_PTR)
        .expect("recursive children field")
        .current_value()
        .expect("recursive children value");
    assert_eq!(
        current,
        Some(json!([{
            "name": "child-1",
            "children": [{
                "name": "grandchild-1"
            }]
        }]))
    );
}

#[test]
fn ultra_complex_matrix_overlay_opens_for_rows_and_cells() {
    let mut app = build_app(wrapped_example_fragment(MATRIX_SCHEMA_PTR, "matrix"));

    {
        let form_state = app.root_form_mut();
        focus_field(form_state, MATRIX_PTR);
        assert!(
            form_state
                .focused_field_mut()
                .unwrap()
                .composite_list_add_entry()
        );
    }
    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        1,
        "matrix should open a row overlay instead of ignoring Ctrl+E/Enter"
    );

    {
        let overlay = app
            .active_overlay_mut()
            .map(|overlay| overlay.form_state_mut())
            .expect("matrix row overlay");
        assert!(
            overlay.field_by_pointer("/__value").is_some(),
            "row overlay should expose the wrapped inner array field"
        );
        focus_field(overlay, "/__value");
        assert!(
            overlay
                .focused_field_mut()
                .unwrap()
                .composite_list_add_entry_with_variant(0)
        );
    }

    open_overlay(&mut app);
    assert_eq!(
        app.overlay_depth(),
        2,
        "matrix row cells should open a second overlay instead of staying inert"
    );

    let overlay = app
        .active_overlay_mut()
        .map(|overlay| overlay.form_state_mut())
        .expect("matrix cell overlay");
    let field = overlay
        .field_by_pointer("/__value")
        .expect("wrapped null cell field");
    match &field.schema.kind {
        FieldKind::Enum { values, .. } => {
            assert_eq!(values, &vec![Value::Null]);
        }
        other => panic!("null matrix variant should be a fixed null enum, got {other:?}"),
    }
    assert_eq!(
        field.current_value().expect("null cell current value"),
        Some(Value::Null)
    );
}
