use super::{ComponentKind, palette::ComponentPalette};

pub(crate) fn format_collection_value(
    label: &str,
    len: usize,
    selection: Option<String>,
    hint: &str,
) -> String {
    if len == 0 {
        format!("{label}: empty {hint}").trim_end().to_owned()
    } else {
        let selected = selection.unwrap_or_else(|| "<no selection>".to_string());
        format!("{label}[{len}] • {selected} {hint}")
            .trim_end()
            .to_owned()
    }
}

pub(crate) fn list_hint_for(kind: ComponentKind, palette: &ComponentPalette) -> String {
    match kind {
        ComponentKind::CompositeList | ComponentKind::KeyValue | ComponentKind::ScalarArray => {
            palette.collection.list_hint.to_string()
        }
        _ => String::new(),
    }
}

#[derive(Debug, Clone)]
pub(crate) struct EntryPanelState {
    pub entries: Vec<String>,
    pub selected: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct OverlayContext {
    pub title: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub entry_panel: Option<EntryPanelState>,
}

impl OverlayContext {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            instructions: None,
            entry_panel: None,
        }
    }
}
