use anyhow::{Result, anyhow};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::Deserialize;
use std::sync::{Arc, LazyLock};

use super::{
    commands::{Command, FieldCommand, HostCommands},
    input::KeyAction,
};
use crate::keymap_spec;

pub(super) const DEFAULT_JSON: &str =
    include_str!(concat!(env!("OUT_DIR"), "/default.keymap.json"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum KeymapContext {
    Default,
    Collection,
    Overlay,
    OverlayEntries,
    Popup,
    Help,
    TextInput,
    NumericInput,
    BooleanInput,
    EnumInput,
    MultiSelectInput,
    CompositeInput,
    ArrayBufferInput,
    MultilineInput,
    RangeInput,
    Content,
}

impl KeymapContext {
    fn from_str(raw: &str) -> Option<Self> {
        match raw {
            "default" => Some(KeymapContext::Default),
            "collection" => Some(KeymapContext::Collection),
            "overlayEntries" => Some(KeymapContext::OverlayEntries),
            "overlay" => Some(KeymapContext::Overlay),
            "popup" => Some(KeymapContext::Popup),
            "help" => Some(KeymapContext::Help),
            "multiline" => Some(KeymapContext::MultilineInput),
            "range" => Some(KeymapContext::RangeInput),
            "content" => Some(KeymapContext::Content),
            "text" | "textInput" | "text-input" => Some(KeymapContext::TextInput),
            "numeric" | "numericInput" | "numeric-input" => Some(KeymapContext::NumericInput),
            "boolean" | "booleanInput" | "boolean-input" => Some(KeymapContext::BooleanInput),
            "enum" | "enumInput" | "enum-input" => Some(KeymapContext::EnumInput),
            "multiSelect" | "multi-select" | "multiSelectInput" | "multi-select-input" => {
                Some(KeymapContext::MultiSelectInput)
            }
            "composite" | "compositeInput" | "composite-input" => {
                Some(KeymapContext::CompositeInput)
            }
            "arrayBuffer" | "array-buffer" | "arrayBufferInput" | "array-buffer-input" => {
                Some(KeymapContext::ArrayBufferInput)
            }
            _ => None,
        }
    }
}

pub(crate) fn field_contexts(
    kind: crate::tui::state::field::components::ComponentKind,
    schema: &crate::tui::model::FieldSchema,
) -> Vec<KeymapContext> {
    use crate::tui::{model::FieldKind, state::field::components::ComponentKind as K};
    use KeymapContext as C;
    match kind {
        K::TextInput if schema.presentation.is_multiline() => vec![C::MultilineInput, C::TextInput],
        K::TextInput
            if matches!(
                schema.kind.non_nullable(),
                FieldKind::Integer | FieldKind::Number
            ) =>
        {
            vec![C::NumericInput]
        }
        K::TextInput => vec![C::TextInput],
        K::Range => vec![C::RangeInput, C::NumericInput],
        K::Bool => vec![C::BooleanInput],
        // Constant discriminators render as single-choice enums. Arrows can
        // navigate away because there is no other choice to select.
        K::Enum if matches!(schema.kind.non_nullable(), FieldKind::Enum { values, .. } if values.len() <= 1) => {
            Vec::new()
        }
        K::Enum => vec![C::EnumInput],
        K::MultiSelect => vec![C::MultiSelectInput],
        K::Composite => vec![C::CompositeInput],
        K::ArrayBuffer => vec![C::ArrayBufferInput],
        K::CompositeList | K::ScalarArray | K::KeyValue => vec![C::Collection],
    }
}

/// Characters typed without command modifiers fall through to the focused editor.
pub(crate) fn literal(key: &KeyEvent) -> Option<FieldCommand> {
    match key.code {
        KeyCode::Char(ch) if (key.modifiers & !KeyModifiers::SHIFT).is_empty() => {
            Some(FieldCommand::Insert(ch))
        }
        _ => None,
    }
}

#[derive(Deserialize)]
struct RawEntry {
    id: String,
    description: String,
    contexts: Vec<String>,
    #[serde(default = "default_dispatch")]
    dispatch: bool,
    action: Command,
    combos: Vec<String>,
}

#[derive(Clone, Debug)]
struct KeyBinding {
    id: String,
    action: Command,
    contexts: Vec<KeymapContext>,
    combos: Vec<KeyPattern>,
    description: String,
    dispatch: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HelpEntry {
    pub(crate) keys: String,
    pub(crate) action: String,
}

impl KeyBinding {
    fn from_raw(raw: RawEntry) -> Result<Self> {
        let contexts = raw
            .contexts
            .iter()
            .map(|ctx| {
                KeymapContext::from_str(ctx)
                    .ok_or_else(|| anyhow!("unknown context {ctx} in keymap entry {}", raw.id))
            })
            .collect::<Result<Vec<_>>>()?;
        anyhow::ensure!(
            !contexts.is_empty(),
            "keymap entry {} must declare contexts",
            raw.id
        );
        let combos = raw
            .combos
            .iter()
            .map(|combo| {
                KeyPattern::parse(combo)
                    .map_err(|err| anyhow!("failed to parse combo '{combo}' for {}: {err}", raw.id))
            })
            .collect::<Result<Vec<_>>>()?;
        anyhow::ensure!(
            !combos.is_empty(),
            "keymap entry {} must declare combos",
            raw.id
        );
        Ok(Self {
            id: raw.id,
            action: match raw.action {
                Command::Field {
                    edit: FieldCommand::ToggleCheckbox,
                } => Command::ToggleCheckbox,
                action => action,
            },
            contexts,
            combos,
            description: raw.description,
            dispatch: raw.dispatch,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct KeyPattern {
    matcher: CodeMatcher,
    required: KeyModifiers,
    allow_shift: bool,
    display: String,
}

impl KeyPattern {
    fn same_chord(&self, other: &Self) -> bool {
        self.matcher == other.matcher
            && self.required == other.required
            && self.allow_shift == other.allow_shift
    }

    /// A plain letter binding also accepts Shift on terminals that report letter case separately.
    fn covers_displayed_chord(&self, other: &Self) -> bool {
        self.matcher == other.matcher
            && (self.required == other.required
                || self.allow_shift && (self.required | KeyModifiers::SHIFT) == other.required)
    }

    fn parse(spec: &str) -> Result<Self, String> {
        let display = spec.trim().to_string();
        if display.is_empty() {
            return Err("combo cannot be empty".into());
        }
        let mut tokens = display
            .split('+')
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>();
        if tokens.is_empty() {
            return Err("combo must contain key".into());
        }
        let key_token = tokens.pop().unwrap();
        let matcher = CodeMatcher::from_token(key_token)?;
        let mut required = KeyModifiers::empty();
        for token in tokens {
            match token.to_lowercase().as_str() {
                "ctrl" | "control" => required |= KeyModifiers::CONTROL,
                "shift" => required |= KeyModifiers::SHIFT,
                "alt" => required |= KeyModifiers::ALT,
                other => {
                    return Err(format!("unsupported modifier '{other}'"));
                }
            }
        }
        let allow_shift = matcher.allows_extra_shift() && !required.contains(KeyModifiers::SHIFT);
        Ok(Self {
            matcher,
            required,
            allow_shift,
            display,
        })
    }

    fn matches(&self, key: &KeyEvent) -> bool {
        if !self.matcher.matches(&key.code) {
            return false;
        }
        if !modifiers_include(key.modifiers, self.required) {
            return false;
        }
        let extra = remove_modifiers(key.modifiers, self.required);
        if self.allow_shift {
            let tolerated = extra & !KeyModifiers::SHIFT;
            tolerated.is_empty()
        } else {
            extra.is_empty()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CodeMatcher {
    Literal(KeyCode),
    Alpha(char),
}

impl CodeMatcher {
    fn from_token(token: &str) -> Result<Self, String> {
        let normalized = token.to_lowercase();
        let matcher = match normalized.as_str() {
            "tab" => CodeMatcher::Literal(KeyCode::Tab),
            "backtab" | "shift+tab" => CodeMatcher::Literal(KeyCode::BackTab),
            "space" => CodeMatcher::Literal(KeyCode::Char(' ')),
            "enter" => CodeMatcher::Literal(KeyCode::Enter),
            "esc" | "escape" => CodeMatcher::Literal(KeyCode::Esc),
            "left" => CodeMatcher::Literal(KeyCode::Left),
            "right" => CodeMatcher::Literal(KeyCode::Right),
            "up" => CodeMatcher::Literal(KeyCode::Up),
            "down" => CodeMatcher::Literal(KeyCode::Down),
            "home" => CodeMatcher::Literal(KeyCode::Home),
            "end" => CodeMatcher::Literal(KeyCode::End),
            "pageup" => CodeMatcher::Literal(KeyCode::PageUp),
            "pagedown" => CodeMatcher::Literal(KeyCode::PageDown),
            "delete" | "del" => CodeMatcher::Literal(KeyCode::Delete),
            "backspace" => CodeMatcher::Literal(KeyCode::Backspace),
            other => {
                if other.len() == 1 {
                    CodeMatcher::Alpha(other.chars().next().unwrap())
                } else {
                    return Err(format!("unsupported key '{token}'"));
                }
            }
        };
        Ok(matcher)
    }

    fn matches(&self, code: &KeyCode) -> bool {
        match (self, code) {
            (CodeMatcher::Literal(expected), actual) => actual == expected,
            (CodeMatcher::Alpha(expected), KeyCode::Char(actual)) => {
                actual.to_ascii_lowercase() == *expected
            }
            _ => false,
        }
    }

    fn allows_extra_shift(&self) -> bool {
        matches!(
            self,
            CodeMatcher::Alpha(_) | CodeMatcher::Literal(KeyCode::BackTab)
        )
    }
}

#[derive(Debug, Clone)]
pub(crate) struct KeymapStore {
    bindings: Vec<KeyBinding>,
}

impl KeymapStore {
    fn parse(raw: &str) -> Result<Self> {
        let entries: Vec<RawEntry> = serde_json::from_str(raw)?;
        keymap_spec::validate_unique_ids(entries.iter().map(|entry| entry.id.as_str()))
            .map_err(|err| anyhow!(err))?;
        let bindings = entries
            .into_iter()
            .map(KeyBinding::from_raw)
            .collect::<Result<_>>()?;
        Ok(Self { bindings })
    }

    pub fn from_json(raw: &str) -> Result<Self> {
        let mut store = Self::parse(raw)?;
        let defaults = default_store();
        // Older flat keymaps named field edits but left those rows help-only.
        // Recover their semantic actions from the same shipped declarations.
        let mut bindings = Vec::new();
        for mut binding in store.bindings {
            // In the original flat file Esc was shown under resetStatus in overlays;
            // the controller actually used that key to close the editor.
            if binding.id == "status.reset"
                && matches!(binding.action, Command::ResetStatus)
                && binding.contexts.contains(&KeymapContext::Default)
                && binding.combos.len() == 1
                && binding.combos[0].matches(&KeyEvent::from(KeyCode::Esc))
            {
                binding.contexts.retain(|c| *c != KeymapContext::Overlay);
            }

            if !binding.dispatch && matches!(binding.action, Command::None) {
                let mut restored = false;
                for default in defaults
                    .bindings
                    .iter()
                    .filter(|b| b.action.is_field_edit())
                {
                    if default.id == binding.id {
                        binding.action = default.action.clone();
                        binding.dispatch = true;
                        break;
                    }
                    if default
                        .id
                        .strip_prefix(&binding.id)
                        .is_some_and(|suffix| suffix.starts_with('.'))
                    {
                        let mut part = binding.clone();
                        part.combos
                            .retain(|key| default.combos.iter().any(|other| key.same_chord(other)));
                        if !part.combos.is_empty() {
                            part.action = default.action.clone();
                            part.dispatch = true;
                            bindings.push(part);
                            restored = true;
                        }
                    }
                }
                if restored {
                    continue;
                }
            }
            bindings.push(binding);
        }
        // Text editing previously survived a partial custom global keymap. Keep
        // unconfigured field defaults but remove old shortcuts when an edit is rebound.
        for default in &defaults.bindings {
            if !(default.action.is_field_edit()
                || matches!(default.action, Command::OverlayClose)
                || default.contexts.contains(&KeymapContext::OverlayEntries))
            {
                continue;
            }
            let replaced = bindings.iter().any(|binding| {
                binding.id == default.id
                    || (binding.action == default.action
                        && binding
                            .contexts
                            .iter()
                            .any(|c| default.contexts.contains(c)))
            });
            if !replaced {
                bindings.push(default.clone());
            }
        }
        store.bindings = bindings;
        Ok(store)
    }

    pub fn builtin() -> Self {
        Self::parse(DEFAULT_JSON).expect("invalid built-in keymap")
    }

    pub(crate) fn validate_hosts(&self, hosts: &HostCommands) -> Result<()> {
        for binding in &self.bindings {
            if let Command::Host { name } = &binding.action {
                anyhow::ensure!(
                    !binding.contexts.iter().any(|c| matches!(
                        c,
                        KeymapContext::Help
                            | KeymapContext::Popup
                            | KeymapContext::Content
                            | KeymapContext::OverlayEntries
                    )),
                    "host command {name} requires a focused field context"
                );

                anyhow::ensure!(
                    hosts.get(name).is_some(),
                    "keymap entry {} refers to an unregistered host command {name}",
                    binding.id
                );
            }
        }
        Ok(())
    }

    pub(crate) fn command(&self, key: &KeyEvent, contexts: &[KeymapContext]) -> Option<&Command> {
        contexts.iter().find_map(|context| {
            self.bindings
                .iter()
                .find(|binding| {
                    binding.dispatch
                        && binding.contexts.contains(context)
                        && binding.combos.iter().any(|combo| combo.matches(key))
                })
                .map(|binding| &binding.action)
        })
    }

    pub(crate) fn field_edit(
        &self,
        key: &KeyEvent,
        contexts: &[KeymapContext],
    ) -> Option<FieldCommand> {
        match self.command(key, contexts) {
            Some(Command::Field { edit }) => Some(*edit),
            Some(Command::ToggleCheckbox) => Some(FieldCommand::ToggleCheckbox),
            Some(_) => None,
            None => literal(key),
        }
    }

    pub fn classify(&self, key: &KeyEvent) -> Option<KeyAction> {
        self.command(
            key,
            &[
                KeymapContext::Default,
                KeymapContext::Collection,
                KeymapContext::Overlay,
            ],
        )
        .cloned()
        .map(Command::legacy)
    }

    #[cfg(test)]
    pub fn classify_for_contexts(
        &self,
        key: &KeyEvent,
        contexts: &[KeymapContext],
    ) -> Option<KeyAction> {
        self.command(key, contexts).cloned().map(Command::legacy)
    }

    pub fn help_text(&self, context: KeymapContext) -> Option<String> {
        self.help_text_for_contexts(&[context])
    }

    pub fn help_text_for_contexts(&self, contexts: &[KeymapContext]) -> Option<String> {
        let entries = self.help_entries_for_contexts(contexts);
        (!entries.is_empty()).then(|| {
            entries
                .iter()
                .map(|entry| format!("{} -> {}", entry.keys, entry.action))
                .collect::<Vec<_>>()
                .join(" • ")
        })
    }

    pub(crate) fn help_entries(&self, context: KeymapContext) -> Vec<HelpEntry> {
        self.help_entries_for_contexts(&[context])
    }

    pub(crate) fn help_entries_for_contexts(&self, contexts: &[KeymapContext]) -> Vec<HelpEntry> {
        self.active_bindings(contexts)
            .into_iter()
            .map(|(binding, keys)| HelpEntry {
                keys: keys.join("/"),
                action: binding.description.clone(),
            })
            .collect()
    }

    pub(crate) fn first_key(&self, command: &Command, contexts: &[KeymapContext]) -> Option<&str> {
        self.active_bindings(contexts)
            .into_iter()
            .find(|(b, _)| &b.action == command)
            .map(|(_, keys)| keys[0])
    }

    fn active_bindings(&self, contexts: &[KeymapContext]) -> Vec<(&KeyBinding, Vec<&str>)> {
        let mut seen: Vec<&KeyPattern> = Vec::new();
        let mut entries = Vec::new();
        for context in contexts {
            for binding in self
                .bindings
                .iter()
                .filter(|b| b.dispatch && b.contexts.contains(context))
            {
                let mut keys = Vec::new();
                for key in &binding.combos {
                    if !seen
                        .iter()
                        .any(|previous| previous.covers_displayed_chord(key))
                    {
                        seen.push(key);
                        keys.push(key.display.as_str());
                    }
                }
                if !keys.is_empty() {
                    entries.push((binding, keys));
                }
            }
        }
        entries
    }
}

static DEFAULT_STORE: LazyLock<Arc<KeymapStore>> =
    LazyLock::new(|| Arc::new(KeymapStore::builtin()));

pub(crate) fn default_store() -> Arc<KeymapStore> {
    DEFAULT_STORE.clone()
}

fn modifiers_include(actual: KeyModifiers, required: KeyModifiers) -> bool {
    actual.contains(required)
}

fn remove_modifiers(actual: KeyModifiers, required: KeyModifiers) -> KeyModifiers {
    KeyModifiers::from_bits_truncate(actual.bits() & !required.bits())
}

fn default_dispatch() -> bool {
    true
}
