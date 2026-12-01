use super::{AppPopup, HelpOverlayState};
use crate::tui::content::{ContentViewer, ViewerLayer};
use ratatui::layout::Rect;

#[derive(Default)]
pub(super) enum Modal {
    #[default]
    None,
    Popup(AppPopup),
    Content {
        viewer: Box<ContentViewer>,
        previous: Box<Modal>,
    },
    Help {
        panel: HelpOverlayState,
        previous: Box<Modal>,
    },
}

impl Modal {
    pub fn popup(&self) -> Option<&AppPopup> {
        match self {
            Self::Popup(popup) => Some(popup),
            Self::Help { previous, .. } => previous.popup(),
            _ => None,
        }
    }

    pub fn content(&self) -> Option<&ContentViewer> {
        match self {
            Self::Content { viewer, .. } => Some(viewer),
            Self::Help { previous, .. } => previous.content(),
            _ => None,
        }
    }

    pub fn poll(&mut self, area: Rect) -> bool {
        match self {
            Self::Content { viewer, .. } => viewer.poll(area, ViewerLayer::Active),
            Self::Help { previous, .. } => {
                if let Self::Content { viewer, .. } = previous.as_mut() {
                    viewer.poll(area, ViewerLayer::Covered);
                }
                false
            }
            Self::None | Self::Popup(_) => false,
        }
    }

    pub fn help(&self) -> Option<&HelpOverlayState> {
        match self {
            Self::Help { panel, .. } => Some(panel),
            _ => None,
        }
    }

    pub fn show_content(&mut self, viewer: ContentViewer) {
        match self {
            Self::None | Self::Popup(_) => {
                *self = Self::Content {
                    viewer: Box::new(viewer),
                    previous: Box::new(std::mem::take(self)),
                };
            }
            Self::Help { .. } | Self::Content { .. } => {}
        }
    }

    pub fn show_help(&mut self, panel: HelpOverlayState) {
        match self {
            Self::Help { .. } => return,
            Self::Content { viewer, .. } => {
                if let Some(image) = viewer.image_mut() {
                    image.hide();
                }
            }
            Self::None | Self::Popup(_) => {}
        }
        *self = Self::Help {
            panel,
            previous: Box::new(std::mem::take(self)),
        };
    }

    pub fn close(&mut self) {
        *self = match std::mem::take(self) {
            Self::Content { previous, .. } | Self::Help { previous, .. } => *previous,
            Self::Popup(_) | Self::None => Self::None,
        };
    }
}
