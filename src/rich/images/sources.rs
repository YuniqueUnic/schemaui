//! Rewrite image locations in typed fields and in the schema copies used to open nested editors.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::{
    rich::{RichContentId, collect_node},
    ui_ast::{RichContent, UiAst, UiNode, UiNodeKind},
};

pub(super) fn rewrite(ast: &mut UiAst, mut replacement: impl FnMut(&str) -> Option<String>) {
    let mut contents = Vec::new();
    for node in &ast.roots {
        collect_node(node, &mut contents);
    }
    let mut sources = BTreeMap::new();
    for content in contents {
        if let RichContent::Image { src, .. } = content {
            sources
                .entry(RichContentId::of(content))
                .or_insert_with(|| replacement(src));
        }
    }
    if sources.values().all(Option::is_none) {
        return;
    }
    for node in &mut ast.roots {
        rewrite_node(node, &sources);
    }
}

type Sources = BTreeMap<RichContentId, Option<String>>;

fn replace(src: &mut String, sources: &Sources) {
    if let Some(Some(replacement)) = sources.get(&RichContentId::from_source("image", src)) {
        src.clone_from(replacement);
    }
}

fn rewrite_node(node: &mut UiNode, sources: &Sources) {
    if let Some(RichContent::Image { src, .. }) = &mut node.content {
        replace(src, sources);
    }
    rewrite_kind(&mut node.kind, sources);
}

fn rewrite_kind(kind: &mut UiNodeKind, sources: &Sources) {
    match kind {
        UiNodeKind::Field { enum_details, .. } => {
            for detail in enum_details.iter_mut().flatten() {
                if let Some(RichContent::Image { src, .. }) = &mut detail.content {
                    replace(src, sources);
                }
            }
        }
        UiNodeKind::Object { children, .. } => {
            for child in children {
                rewrite_node(child, sources);
            }
        }
        UiNodeKind::Array { item, .. } => rewrite_kind(item, sources),
        UiNodeKind::KeyValue { template } => {
            rewrite_kind(&mut template.value_kind, sources);
            for schema in [
                &mut template.key_schema,
                &mut template.value_schema,
                &mut template.entry_schema,
            ] {
                rewrite_schema(schema, sources);
            }
        }
        UiNodeKind::Composite { variants, .. } => {
            for variant in variants {
                rewrite_kind(&mut variant.node, sources);
                rewrite_schema(&mut variant.schema, sources);
            }
        }
    }
}

// Only schema positions contain annotations. An example, default or enum value
// may have an identically shaped object and must keep its user data verbatim.
fn rewrite_schema(schema: &mut Value, sources: &Sources) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    for (keyword, value) in object {
        match keyword.as_str() {
            "x-content" => rewrite_hint(value, sources),
            "x-options" => {
                if let Some(options) = value.as_array_mut() {
                    for option in options {
                        if let Some(content) = option.get_mut("content") {
                            rewrite_hint(content, sources);
                        }
                    }
                }
            }
            "properties" | "patternProperties" | "$defs" | "definitions" | "dependentSchemas"
            | "dependencies" => {
                if let Some(map) = value.as_object_mut() {
                    for child in map.values_mut() {
                        rewrite_schema(child, sources);
                    }
                }
            }
            "allOf" | "anyOf" | "oneOf" | "prefixItems" | "items" => {
                if let Some(items) = value.as_array_mut() {
                    for child in items {
                        rewrite_schema(child, sources);
                    }
                } else {
                    rewrite_schema(value, sources);
                }
            }
            "additionalProperties"
            | "additionalItems"
            | "propertyNames"
            | "contains"
            | "if"
            | "then"
            | "else"
            | "not"
            | "unevaluatedProperties"
            | "unevaluatedItems" => rewrite_schema(value, sources),
            _ => {}
        }
    }
}

fn rewrite_hint(content: &mut Value, sources: &Sources) {
    if content.get("type").and_then(Value::as_str) == Some("image")
        && let Some(Value::String(src)) = content.get_mut("src")
    {
        replace(src, sources);
    }
}
