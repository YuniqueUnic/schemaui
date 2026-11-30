mod builder;
mod input;
mod lists;
mod value_ops;

use crate::{
    tui::model::FieldSchema,
    ui_ast::{FieldControl, RichContent},
};
use std::borrow::Cow;

use super::components::{ComponentKind, FieldComponent, helpers::OverlayContext};

#[derive(Debug, Clone)]
pub struct FieldState {
    pub schema: FieldSchema,
    pub(crate) component: Box<dyn FieldComponent>,
    palette: std::sync::Arc<super::components::ComponentPalette>,
    pub dirty: bool,
    pub(crate) edited: bool,
    pub error: Option<String>,
}

impl FieldState {
    pub(crate) fn content(&self) -> impl Iterator<Item = Cow<'_, RichContent>> {
        let presentation = &self.schema.presentation;
        (presentation.control == Some(FieldControl::Mermaid))
            .then(|| {
                Cow::Owned(RichContent::Mermaid {
                    source: self.display_value(),
                })
            })
            .into_iter()
            .chain(presentation.content.as_ref().map(Cow::Borrowed))
    }

    #[allow(dead_code)]
    pub fn component_kind(&self) -> ComponentKind {
        self.component.kind()
    }

    pub(crate) fn overlay_context(&self) -> Option<OverlayContext> {
        self.component.overlay_context(&self.schema)
    }
}
