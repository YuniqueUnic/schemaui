use ratatui::{Frame, layout::Rect};

use crate::{
    tui::app::{
        input::KeyAction,
        options::{ImageCellSize, ImageProtocol},
    },
    ui_ast::RichContent,
};

pub(crate) struct ContentRenderer;

impl ContentRenderer {
    pub fn new(_: ImageProtocol, _: Option<ImageCellSize>) -> Self {
        Self
    }

    pub(super) fn open(&mut self, _: &RichContent) -> Result<ImagePreview, String> {
        Err("Image preview requires the native `tui-images` feature; showing source.".into())
    }
}

pub(super) enum ImagePreview {}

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
    pub fn poll(&mut self, _: Rect, _: Rect) -> Result<(), String> {
        match *self {}
    }
    pub fn draw(&self, _: &mut Frame<'_>, _: Rect) {
        match *self {}
    }
}
