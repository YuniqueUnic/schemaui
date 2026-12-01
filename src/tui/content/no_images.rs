use ratatui::{Frame, layout::Rect};

use crate::{
    tui::app::{
        input::KeyAction,
        options::{ImageCellSize, ImageProtocol},
    },
    ui_ast::RichContent,
};

use super::{PreviewReason, ViewerLayer};

pub(crate) struct ContentRenderer;

impl ContentRenderer {
    pub fn new(_: ImageProtocol, _: Option<ImageCellSize>, _: crate::rich::ImageOptions) -> Self {
        Self
    }

    pub(super) fn open(&mut self, _: &RichContent) -> Result<ImagePreview, PreviewReason> {
        Err(PreviewReason::Unsupported(
            "Image preview requires the native `tui-images` feature; showing source.".into(),
        ))
    }
}

pub(crate) enum ImagePreview {}

impl ImagePreview {
    pub fn navigate(&mut self, _: KeyAction) {
        match *self {}
    }
    pub fn hide(&mut self) {
        match *self {}
    }
    pub fn invalidate(&mut self) {
        match *self {}
    }
    pub fn has_frame(&self) -> bool {
        match *self {}
    }
    pub fn pending(&self) -> bool {
        match *self {}
    }
    pub fn description(&self) -> String {
        match *self {}
    }
    pub(super) fn poll(&mut self, _: Rect, _: Rect, _: ViewerLayer) -> Result<(), PreviewReason> {
        match *self {}
    }
    pub fn draw(&self, _: &mut Frame<'_>, _: Rect) {
        match *self {}
    }
}
