use crate::tests::tui::fixtures::{composite_list_schema, runtime_form_state};
use serde_json::json;

#[test]
fn removing_every_entry_clears_selection_and_leaves_an_empty_collection() {
    for (kind, schema, initial) in [
        (
            "scalar array",
            json!({"type":"array","items":{"type":"string"}}),
            json!(["a", "b"]),
        ),
        ("composite list", composite_list_schema(), json!(["a", "b"])),
        (
            "key/value",
            json!({"type":"object","additionalProperties":{"type":"string"}}),
            json!({"a":"1","b":"2"}),
        ),
    ] {
        let mut form = runtime_form_state(
            &json!({"type":"object","required":["items"],"properties":{"items":schema}}),
        );
        form.seed_from_value(&json!({"items":initial}));
        let field = form.field_mut_by_pointer("/items").unwrap();
        for len in [2, 1, 0] {
            let entries = field
                .composite_list_panel()
                .map_or(0, |(items, _)| items.len());
            assert_eq!(entries, len, "{kind}");
            assert_eq!(
                field.composite_list_selected_index(),
                (len > 0).then_some(0),
                "{kind}"
            );
            assert_eq!(field.composite_list_remove_entry(), len > 0, "{kind}");
        }
        let saved = form.try_build_value().unwrap();
        assert_eq!(
            saved["items"],
            if initial.is_object() {
                json!({})
            } else {
                json!([])
            },
            "{kind}"
        );
    }
}
