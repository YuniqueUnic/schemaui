use std::{collections::BTreeMap, fmt, sync::Arc};

use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::input::KeyAction;

/// The JSON Pointer of the focused field in the document being edited.
pub type JsonPointer = str;

/// A host command only reads its focused field. A replacement uses that field's normal
/// editing and validation path. A rejection leaves both the value and edit buffer intact.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandOutcome {
    Unchanged,
    Replace(Value),
    Reject(String),
}

type Handler = dyn Fn(&JsonPointer, Option<&Value>) -> CommandOutcome + Send + Sync + 'static;

#[derive(Clone, Default)]
pub(crate) struct HostCommands(BTreeMap<String, Arc<Handler>>);

impl fmt::Debug for HostCommands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.0.keys()).finish()
    }
}

impl HostCommands {
    pub fn register(
        &mut self,
        name: String,
        handler: impl Fn(&JsonPointer, Option<&Value>) -> CommandOutcome + Send + Sync + 'static,
    ) -> Result<()> {
        let id = name.strip_prefix("host:").unwrap_or_default();
        ensure!(
            id.starts_with(|c: char| c.is_ascii_alphabetic())
                && id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)),
            "host command names must use the host: namespace followed by an identifier: {name}"
        );
        ensure!(!self.0.contains_key(&name), "duplicate host command {name}");
        self.0.insert(name, Arc::new(handler));
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&Arc<Handler>> {
        self.0.get(name)
    }
}

/// Semantic edits understood by field components. Literal character input comes from the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FieldCommand {
    CursorLeft,
    CursorRight,
    LineStart,
    LineEnd,
    BufferStart,
    BufferEnd,
    LineUp,
    LineDown,
    Backspace,
    Delete,
    DeleteWord,
    Undo,
    Redo,
    Newline,
    Clear,
    Increment,
    Decrement,
    IncrementFast,
    DecrementFast,
    LowerEndpoint,
    UpperEndpoint,
    Previous,
    Next,
    ToggleCheckbox,
    #[serde(skip)]
    Insert(char),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum Command {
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
    ContentStep { delta: i32 },
    ContentScroll { horizontal: i32, vertical: i32 },
    ContentPage { delta: i32 },
    ContentZoom { delta: i32 },
    ContentFit,
    ContentHome,
    ContentEnd,
    HelpClose,
    HelpPageStep { delta: i32 },
    HelpShortcutScroll { delta: i32 },
    HelpShortcutPage { delta: i32 },
    HelpShortcutHome,
    HelpShortcutEnd,
    HelpErrorScroll { delta: i32 },
    PopupClose,
    PopupSelect { delta: i32 },
    PopupToggle,
    PopupApply,
    FieldStep { delta: i32 },
    SectionStep { delta: i32 },
    RootStep { delta: i32 },
    ListAddEntry,
    ListRemoveEntry,
    ListMove { delta: i32 },
    ListSelect { delta: i32 },
    OverlayClose,
    OverlayEntryStep { delta: i32 },
    ToggleCheckbox,
    Field { edit: FieldCommand },
    Host { name: String },
    None,
}

impl Command {
    pub(crate) fn is_field_edit(&self) -> bool {
        matches!(self, Self::Field { .. } | Self::ToggleCheckbox)
    }

    pub(crate) fn legacy(self) -> KeyAction {
        match self {
            Command::Save => KeyAction::Save,
            Command::Quit => KeyAction::Quit,
            Command::Leave => KeyAction::Leave,
            Command::ResetStatus => KeyAction::ResetStatus,
            Command::TogglePopup => KeyAction::TogglePopup,
            Command::EditComposite => KeyAction::EditComposite,
            Command::ShowHelp => KeyAction::ShowHelp,
            Command::ViewContent => KeyAction::ViewContent,
            Command::ContentClose => KeyAction::ContentClose,
            Command::ContentToggleSource => KeyAction::ContentToggleSource,
            Command::ContentStep { delta } => KeyAction::ContentStep(delta),
            Command::ContentScroll {
                horizontal,
                vertical,
            } => KeyAction::ContentScroll(horizontal, vertical),
            Command::ContentPage { delta } => KeyAction::ContentPage(delta),
            Command::ContentZoom { delta } => KeyAction::ContentZoom(delta),
            Command::ContentFit => KeyAction::ContentFit,
            Command::ContentHome => KeyAction::ContentHome,
            Command::ContentEnd => KeyAction::ContentEnd,
            Command::HelpClose => KeyAction::HelpClose,
            Command::HelpPageStep { delta } => KeyAction::HelpPageStep(delta),
            Command::HelpShortcutScroll { delta } => KeyAction::HelpShortcutScroll(delta),
            Command::HelpShortcutPage { delta } => KeyAction::HelpShortcutPage(delta),
            Command::HelpShortcutHome => KeyAction::HelpShortcutHome,
            Command::HelpShortcutEnd => KeyAction::HelpShortcutEnd,
            Command::HelpErrorScroll { delta } => KeyAction::HelpErrorScroll(delta),
            Command::PopupClose => KeyAction::PopupClose,
            Command::PopupSelect { delta } => KeyAction::PopupSelect(delta),
            Command::PopupToggle => KeyAction::PopupToggle,
            Command::PopupApply => KeyAction::PopupApply,
            Command::FieldStep { delta } => KeyAction::FieldStep(delta),
            Command::SectionStep { delta } => KeyAction::SectionStep(delta),
            Command::RootStep { delta } => KeyAction::RootStep(delta),
            Command::ListAddEntry => KeyAction::ListAddEntry,
            Command::ListRemoveEntry => KeyAction::ListRemoveEntry,
            Command::ListMove { delta } => KeyAction::ListMove(delta),
            Command::ListSelect { delta } => KeyAction::ListSelect(delta),
            _ => KeyAction::None,
        }
    }
}
