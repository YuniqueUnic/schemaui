use std::sync::Arc;

use crossterm::event::KeyEvent;

use crate::tui::state::FormCommand;

use super::keymap::KeymapStore;

#[derive(Debug, Clone, Copy)]
pub enum KeyAction {
    Save,
    Quit,
    Leave,
    ResetStatus,
    TogglePopup,
    EditComposite,
    ShowHelp,
    ViewContent,
    ContentClose,
    ContentToggleSource,
    ContentStep(i32),
    ContentScroll(i32, i32),
    ContentPage(i32),
    ContentZoom(i32),
    ContentFit,
    ContentHome,
    ContentEnd,
    HelpClose,
    HelpPageStep(i32),
    HelpShortcutScroll(i32),
    HelpShortcutPage(i32),
    HelpShortcutHome,
    HelpShortcutEnd,
    HelpErrorScroll(i32),
    PopupClose,
    PopupSelect(i32),
    PopupToggle,
    PopupApply,
    FieldStep(i32),
    SectionStep(i32),
    RootStep(i32),
    ListAddEntry,
    ListRemoveEntry,
    ListMove(i32),
    ListSelect(i32),
    Input(KeyEvent),
    None,
}

#[derive(Debug, Clone, Copy)]
pub enum AppCommand {
    Save,
    Quit,
    ResetStatus,
    TogglePopup,
    EditComposite,
    ShowHelp,
    ViewContent,
    ListAddEntry,
    ListRemoveEntry,
    ListMove(i32),
    ListSelect(i32),
}

#[derive(Debug, Clone)]
pub enum CommandDispatch {
    Form(FormCommand),
    App(AppCommand),
    Input(KeyEvent),
    None,
}

/// A physical-key map. The legacy resolve method is retained for callers that
/// already hold a KeyAction. Terminal dispatch executes compiled commands directly.
#[derive(Debug, Clone)]
pub struct KeyBindingMap {
    pub(crate) store: Arc<KeymapStore>,
}

impl KeyBindingMap {
    pub fn builtin() -> Self {
        Self {
            store: super::keymap::default_store(),
        }
    }

    pub fn resolve(&self, action: KeyAction) -> CommandDispatch {
        use KeyAction::*;
        match action {
            FieldStep(delta) => CommandDispatch::Form(if delta < 0 {
                FormCommand::FocusPrevField
            } else {
                FormCommand::FocusNextField
            }),
            SectionStep(delta) => {
                CommandDispatch::Form(FormCommand::FocusNextSection(if delta < 0 {
                    -1
                } else {
                    1
                }))
            }
            RootStep(delta) => {
                CommandDispatch::Form(FormCommand::FocusNextRoot(if delta < 0 { -1 } else { 1 }))
            }
            Input(key) => CommandDispatch::Input(key),
            Save => CommandDispatch::App(AppCommand::Save),
            Quit => CommandDispatch::App(AppCommand::Quit),
            ResetStatus => CommandDispatch::App(AppCommand::ResetStatus),
            TogglePopup => CommandDispatch::App(AppCommand::TogglePopup),
            EditComposite => CommandDispatch::App(AppCommand::EditComposite),
            ShowHelp => CommandDispatch::App(AppCommand::ShowHelp),
            ViewContent => CommandDispatch::App(AppCommand::ViewContent),
            ListAddEntry => CommandDispatch::App(AppCommand::ListAddEntry),
            ListRemoveEntry => CommandDispatch::App(AppCommand::ListRemoveEntry),
            ListSelect(delta) => {
                CommandDispatch::App(AppCommand::ListSelect(if delta < 0 { -1 } else { 1 }))
            }
            ListMove(delta) => {
                CommandDispatch::App(AppCommand::ListMove(if delta < 0 { -1 } else { 1 }))
            }
            _ => CommandDispatch::None,
        }
    }
}

impl Default for KeyBindingMap {
    fn default() -> Self {
        Self::builtin()
    }
}

pub struct InputRouter {
    store: Arc<KeymapStore>,
}

impl InputRouter {
    pub(crate) fn new(store: Arc<KeymapStore>) -> Self {
        Self { store }
    }

    pub fn classify(&self, key: &KeyEvent) -> KeyAction {
        self.store.classify(key).unwrap_or(KeyAction::Input(*key))
    }
}

impl Default for InputRouter {
    fn default() -> Self {
        Self::new(super::keymap::default_store())
    }
}
