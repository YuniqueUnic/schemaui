use anyhow::{Result, anyhow};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Deserializer, de::Error};
use std::sync::{Arc, LazyLock};

use super::commands::{Command, FieldCommand, HostCommands};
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
pub(crate) fn literal(key: &KeyEvent, contexts: &[KeymapContext]) -> Option<FieldCommand> {
    match key.code {
        KeyCode::Char(ch)
            if (key.modifiers & !KeyModifiers::SHIFT).is_empty()
                || (contexts.contains(&KeymapContext::ArrayBufferInput)
                    && (key.modifiers & !(KeyModifiers::ALT | KeyModifiers::SHIFT)).is_empty()) =>
        {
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
    #[serde(deserialize_with = "read_action")]
    action: Option<Command>,
    combos: Vec<String>,
}

// The flat wire format keeps the original top-level checkbox spelling.
fn read_action<'de, D: Deserializer<'de>>(de: D) -> std::result::Result<Option<Command>, D::Error> {
    let raw = serde_json::Value::deserialize(de)?;
    match raw["kind"].as_str() {
        Some("none") => Ok(None),
        Some("toggleCheckbox") => Ok(Some(Command::Field {
            edit: FieldCommand::ToggleCheckbox,
        })),
        _ => serde_json::from_value(raw)
            .map(Some)
            .map_err(D::Error::custom),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BindingKind {
    Executable(Command),
    Disabled(Command),
    Hint,
}

impl BindingKind {
    fn executable(&self) -> Option<&Command> {
        match self {
            Self::Executable(command) => Some(command),
            _ => None,
        }
    }

    fn declared(&self) -> Option<&Command> {
        match self {
            Self::Executable(command) | Self::Disabled(command) => Some(command),
            Self::Hint => None,
        }
    }
}

#[derive(Clone, Debug)]
struct KeyBinding {
    id: String,
    kind: BindingKind,
    contexts: Vec<KeymapContext>,
    combos: Vec<KeyPattern>,
    description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HelpEntry {
    pub(crate) keys: String,
    pub(crate) action: String,
}

impl KeyBinding {
    fn from_raw(raw: RawEntry, defaults: Option<&KeymapStore>) -> Result<Self> {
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
        let kind = match (raw.dispatch, raw.action) {
            (true, Some(command)) => BindingKind::Executable(command),
            (false, Some(command)) => BindingKind::Disabled(command),
            (false, None) => defaults
                .and_then(|defaults| defaults.bindings.iter().find(|entry| entry.id == raw.id))
                .and_then(|entry| entry.kind.executable())
                .filter(|action| action.is_field_edit())
                .cloned()
                .map_or(BindingKind::Hint, BindingKind::Executable),
            (true, None) => BindingKind::Hint,
        };
        Ok(Self {
            id: raw.id,
            kind,
            contexts,
            combos,
            description: raw.description,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chord {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl Chord {
    // Terminals report Shift+Tab as either BackTab or Tab with an explicit Shift modifier.
    fn new(code: KeyCode, modifiers: KeyModifiers) -> Self {
        match code {
            KeyCode::BackTab => Self {
                code: KeyCode::Tab,
                modifiers: modifiers | KeyModifiers::SHIFT,
            },
            KeyCode::Char(ch) => Self {
                code: KeyCode::Char(ch.to_ascii_lowercase()),
                modifiers,
            },
            _ => Self { code, modifiers },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct KeyPattern {
    chord: Chord,
    display: String,
}

impl KeyPattern {
    fn accepts(&self, chord: Chord) -> bool {
        // Character bindings allow the extra Shift emitted by some terminals for uppercase input.
        self.chord.code == chord.code
            && (self.chord.modifiers == chord.modifiers
                || matches!(self.chord.code, KeyCode::Char(ch) if ch != ' ')
                    && (self.chord.modifiers | KeyModifiers::SHIFT) == chord.modifiers)
    }

    fn parse(spec: &str) -> Result<Self, String> {
        let display = spec.trim().to_string();
        if display.is_empty() {
            return Err("combo cannot be empty".into());
        }
        let mut tokens = display
            .split('+')
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .collect::<Vec<_>>();
        let key = tokens.pop().ok_or("combo must contain key")?;
        let code = match key.to_lowercase().as_str() {
            "tab" => KeyCode::Tab,
            "backtab" => KeyCode::BackTab,
            "space" => KeyCode::Char(' '),
            "enter" => KeyCode::Enter,
            "esc" | "escape" => KeyCode::Esc,
            "left" => KeyCode::Left,
            "right" => KeyCode::Right,
            "up" => KeyCode::Up,
            "down" => KeyCode::Down,
            "home" => KeyCode::Home,
            "end" => KeyCode::End,
            "pageup" => KeyCode::PageUp,
            "pagedown" => KeyCode::PageDown,
            "delete" | "del" => KeyCode::Delete,
            "backspace" => KeyCode::Backspace,
            other if other.len() == 1 => KeyCode::Char(char::from(other.as_bytes()[0])),
            _ => return Err(format!("unsupported key '{key}'")),
        };
        let mut modifiers = KeyModifiers::empty();
        for token in tokens {
            modifiers |= match token.to_lowercase().as_str() {
                "ctrl" | "control" => KeyModifiers::CONTROL,
                "shift" => KeyModifiers::SHIFT,
                "alt" => KeyModifiers::ALT,
                other => return Err(format!("unsupported modifier '{other}'")),
            };
        }
        Ok(Self {
            chord: Chord::new(code, modifiers),
            display,
        })
    }

    fn matches(&self, key: &KeyEvent) -> bool {
        self.accepts(Chord::new(key.code, key.modifiers))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct KeymapStore {
    bindings: Vec<KeyBinding>,
}

impl KeymapStore {
    fn parse(raw: &str, defaults: Option<&Self>) -> Result<Self> {
        let entries: Vec<RawEntry> = serde_json::from_str(raw)?;
        keymap_spec::validate_unique_ids(entries.iter().map(|entry| &entry.id))
            .map_err(|err| anyhow!(err))?;
        let mut bindings = Vec::new();
        for entry in entries {
            let mut binding = KeyBinding::from_raw(entry, defaults)?;
            // Released maps listed Esc as resetStatus in both contexts, but the overlay closed on Esc.
            if defaults.is_some()
                && binding.id == "status.reset"
                && binding.kind.executable() == Some(&Command::ResetStatus)
                && binding.contexts.contains(&KeymapContext::Default)
                && binding.contexts.contains(&KeymapContext::Overlay)
                && binding
                    .combos
                    .iter()
                    .any(|key| key.matches(&KeyEvent::from(KeyCode::Esc)))
            {
                let mut other_overlay_keys = binding.clone();
                other_overlay_keys.contexts = vec![KeymapContext::Overlay];
                other_overlay_keys
                    .combos
                    .retain(|key| !key.matches(&KeyEvent::from(KeyCode::Esc)));
                if !other_overlay_keys.combos.is_empty() {
                    bindings.push(other_overlay_keys);
                }
                binding
                    .contexts
                    .retain(|context| *context != KeymapContext::Overlay);
            }
            bindings.push(binding);
        }
        if let Some(defaults) = defaults {
            for default in &defaults.bindings {
                let Some(command) = default.kind.executable() else {
                    continue;
                };
                if !(command.is_field_edit()
                    || *command == Command::OverlayClose
                    || default.contexts.contains(&KeymapContext::OverlayEntries))
                    || bindings.iter().any(|binding| binding.id == default.id)
                {
                    continue;
                }
                let mut inherited = default.clone();
                inherited.contexts.retain(|context| {
                    !bindings.iter().any(|binding| {
                        binding.kind.declared() == Some(command)
                            && binding.contexts.contains(context)
                    })
                });
                if !inherited.contexts.is_empty() {
                    bindings.push(inherited);
                }
            }
        }
        Self::check_chords(&bindings)?;
        Ok(Self { bindings })
    }

    fn check_chords(bindings: &[KeyBinding]) -> Result<()> {
        let mut prior: Vec<(&KeyBinding, &KeyPattern)> = Vec::new();
        for binding in bindings
            .iter()
            .filter(|binding| binding.kind.executable().is_some())
        {
            for key in &binding.combos {
                for (other, previous_key) in &prior {
                    if other.id != binding.id
                        && (key.accepts(previous_key.chord) || previous_key.accepts(key.chord))
                        && let Some(context) = binding
                            .contexts
                            .iter()
                            .find(|ctx| other.contexts.contains(ctx))
                    {
                        anyhow::bail!(
                            "keymap chord {} in {context:?} conflicts between {} and {}",
                            key.display,
                            other.id,
                            binding.id
                        );
                    }
                }
                prior.push((binding, key));
            }
        }
        Ok(())
    }

    /// A flat file replaces editor and modal bindings. Absent field and overlay-entry edits inherit
    /// defaults. An identical ID replaces the entire default row; a different ID rebinding the
    /// same action replaces it only in the listed contexts. Released informational field IDs
    /// recover their semantic edit by exact ID. Unrecognized informational rows remain hints.
    pub fn from_json(raw: &str) -> Result<Self> {
        Self::parse(raw, Some(&default_store()))
    }

    pub fn builtin() -> Self {
        Self::parse(DEFAULT_JSON, None).expect("invalid built-in keymap")
    }

    pub(crate) fn validate_hosts(&self, hosts: &HostCommands) -> Result<()> {
        for binding in &self.bindings {
            if let Some(Command::Host { name }) = binding.kind.declared() {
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
                    binding.kind.executable().is_some()
                        && binding.contexts.contains(context)
                        && binding.combos.iter().any(|combo| combo.matches(key))
                })
                .and_then(|binding| binding.kind.executable())
        })
    }

    pub(crate) fn field_edit(
        &self,
        key: &KeyEvent,
        contexts: &[KeymapContext],
    ) -> Option<FieldCommand> {
        match self.command(key, contexts) {
            Some(Command::Field { edit }) => Some(*edit),
            Some(_) => None,
            None => literal(key, contexts),
        }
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
            .find(|(b, _)| b.kind.executable() == Some(command))
            .map(|(_, keys)| keys[0])
    }

    fn active_bindings(&self, contexts: &[KeymapContext]) -> Vec<(&KeyBinding, Vec<&str>)> {
        let mut seen: Vec<&KeyPattern> = Vec::new();
        let mut entries = Vec::new();
        // Explicit informational rows may describe host-side UI. They never shadow an editor command.
        for hints in [false, true] {
            for context in contexts {
                for binding in self.bindings.iter().filter(|b| {
                    b.contexts.contains(context)
                        && if hints {
                            matches!(b.kind, BindingKind::Hint)
                        } else {
                            b.kind.executable().is_some()
                        }
                }) {
                    let mut keys = Vec::new();
                    for key in &binding.combos {
                        if !seen.iter().any(|previous| previous.accepts(key.chord)) {
                            seen.push(key);
                            keys.push(key.display.as_str());
                        }
                    }
                    if !keys.is_empty() {
                        entries.push((binding, keys));
                    }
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

fn default_dispatch() -> bool {
    true
}
