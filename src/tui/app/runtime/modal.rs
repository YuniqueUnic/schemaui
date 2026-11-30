use super::{AppPopup, HelpOverlayState};
use crate::tui::content::ContentViewer;

pub(super) struct ContentModal {
    pub viewer: ContentViewer,
    pub popup: Option<AppPopup>,
}

#[derive(Default)]
pub(super) enum Modal {
    #[default]
    None,
    Popup(AppPopup),
    Content(Box<ContentModal>),
    Help {
        panel: HelpOverlayState,
        content: Option<Box<ContentModal>>,
    },
}

impl Modal {
    pub fn popup(&self) -> Option<&AppPopup> {
        match self {
            Self::Popup(popup) => Some(popup),
            _ => None,
        }
    }

    pub fn content(&self) -> Option<&ContentModal> {
        match self {
            Self::Content(content)
            | Self::Help {
                content: Some(content),
                ..
            } => Some(content),
            _ => None,
        }
    }

    pub fn help(&self) -> Option<&HelpOverlayState> {
        match self {
            Self::Help { panel, .. } => Some(panel),
            _ => None,
        }
    }

    pub fn show_help(&mut self, panel: HelpOverlayState) {
        let content = match std::mem::take(self) {
            Self::Content(mut content) => {
                content.viewer.suspend();
                Some(content)
            }
            _ => None,
        };
        *self = Self::Help { panel, content };
    }

    pub fn close_help(&mut self) {
        if let Self::Help {
            content: Some(content),
            ..
        } = std::mem::take(self)
        {
            *self = Self::Content(content);
        }
    }
}
