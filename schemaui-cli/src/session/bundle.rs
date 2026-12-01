use schemaui::{DraftStore, OutputOptions};
use serde_json::Value;

#[derive(Debug)]
pub struct SessionBundle {
    pub images: schemaui::rich::ImageOptions,
    pub schema: Value,
    pub defaults: Option<Value>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub output: Option<OutputOptions>,
    #[cfg(any(feature = "web", feature = "tui"))]
    pub(crate) archive: Option<crate::records::RecordArchive>,
    /// Where an interrupted session is picked back up. `None` when this
    /// machine gave us nowhere to keep one.
    pub draft: Option<DraftStore>,
}
