//! Deprecated adapters for code that used the original two-step input interface.
#![allow(deprecated)]

use std::sync::Arc;

use crossterm::event::KeyEvent;

use crate::tui::state::FormCommand;

use super::keymap::KeymapStore;

#[derive(Debug, Clone, Copy)]
#[deprecated(note = "Configure bindings with UiOptions::with_keymap_json.")]
pub enum KeyAction {
    Save,
    Quit,
    Leave,
    ResetStatus,
    TogglePopup,
    EditComposite,
    ShowHelp,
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
#[deprecated(note = "The editor dispatches commands directly from its keymap.")]
pub enum AppCommand {
    Save,
    Quit,
    ResetStatus,
    TogglePopup,
    EditComposite,
    ShowHelp,
    ListAddEntry,
    ListRemoveEntry,
    ListMove(i32),
    ListSelect(i32),
}

#[derive(Debug, Clone)]
#[deprecated(note = "The editor dispatches commands directly from its keymap.")]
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

    #[deprecated(note = "The editor dispatches commands directly from its keymap.")]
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

#[deprecated(note = "Configure bindings with UiOptions::with_keymap_json.")]
pub struct InputRouter {
    store: Arc<KeymapStore>,
}

impl InputRouter {
    pub fn classify(&self, key: &KeyEvent) -> KeyAction {
        use super::keymap::KeymapContext::{Collection, Default, Overlay};
        self.store
            .command(key, &[Default, Collection, Overlay])
            .map(KeyAction::from)
            .unwrap_or(KeyAction::Input(*key))
    }
}

// Only the released adapter projects semantic commands into the old vocabulary.
impl From<&super::commands::Command> for KeyAction {
    fn from(command: &super::commands::Command) -> Self {
        use super::commands::Command as C;
        match command {
            C::Save => Self::Save,
            C::Quit => Self::Quit,
            C::Leave => Self::Leave,
            C::ResetStatus => Self::ResetStatus,
            C::TogglePopup => Self::TogglePopup,
            C::EditComposite => Self::EditComposite,
            C::ShowHelp => Self::ShowHelp,
            C::HelpClose => Self::HelpClose,
            C::HelpShortcutHome => Self::HelpShortcutHome,
            C::HelpShortcutEnd => Self::HelpShortcutEnd,
            C::PopupClose => Self::PopupClose,
            C::PopupToggle => Self::PopupToggle,
            C::PopupApply => Self::PopupApply,
            C::ListAddEntry => Self::ListAddEntry,
            C::ListRemoveEntry => Self::ListRemoveEntry,
            C::HelpPageStep { delta } => Self::HelpPageStep(*delta),
            C::HelpShortcutScroll { delta } => Self::HelpShortcutScroll(*delta),
            C::HelpShortcutPage { delta } => Self::HelpShortcutPage(*delta),
            C::HelpErrorScroll { delta } => Self::HelpErrorScroll(*delta),
            C::PopupSelect { delta } => Self::PopupSelect(*delta),
            C::FieldStep { delta } => Self::FieldStep(*delta),
            C::SectionStep { delta } => Self::SectionStep(*delta),
            C::RootStep { delta } => Self::RootStep(*delta),
            C::ListMove { delta } => Self::ListMove(*delta),
            C::ListSelect { delta } => Self::ListSelect(*delta),
            _ => Self::None,
        }
    }
}
