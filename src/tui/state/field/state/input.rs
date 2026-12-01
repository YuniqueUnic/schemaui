use crate::tui::app::{
    commands::FieldCommand,
    keymap::{self, KeymapContext},
};
use crossterm::event::{KeyCode, KeyEvent};

use super::FieldState;

impl FieldState {
    pub(crate) fn key_contexts(&self) -> Vec<KeymapContext> {
        keymap::field_contexts(self.component.kind(), &self.schema)
    }

    pub fn captures_key(&self, key: &KeyEvent) -> bool {
        matches!(
            keymap::default_store().field_edit(key, &self.key_contexts()),
            Some(
                FieldCommand::Newline
                    | FieldCommand::LineUp
                    | FieldCommand::LineDown
                    | FieldCommand::LowerEndpoint
                    | FieldCommand::UpperEndpoint
            )
        )
    }

    /// Apply a physical key using the shipped bindings when editing a field on its own.
    pub fn handle_key(&mut self, key: &KeyEvent) -> bool {
        keymap::default_store()
            .field_edit(key, &self.key_contexts())
            .is_some_and(|edit| self.edit_binding(edit, key))
    }

    pub(crate) fn edit_binding(&mut self, edit: FieldCommand, key: &KeyEvent) -> bool {
        if edit == FieldCommand::ToggleCheckbox && key.modifiers.is_empty() {
            match key.code {
                KeyCode::Char(' ') if !self.palette.bools.toggle_with_space => return false,
                KeyCode::Left | KeyCode::Right if !self.palette.bools.toggle_with_arrows => {
                    return false;
                }
                _ => {}
            }
        }
        if matches!(
            edit,
            FieldCommand::LowerEndpoint | FieldCommand::UpperEndpoint
        ) {
            return self.component.edit(&self.schema, edit);
        }
        let previous = self.component.current_value(&self.schema);
        let buffer = self.component.edit_buffer().map(str::to_owned);
        if self.component.edit(&self.schema, edit) {
            let current = self.component.current_value(&self.schema);
            if previous != current || buffer.as_deref() != self.component.edit_buffer() {
                self.after_edit();
            }
            true
        } else {
            false
        }
    }

    pub fn paste(&mut self, text: &str) -> bool {
        if self.component.paste(&self.schema, text) {
            self.after_edit();
            true
        } else {
            false
        }
    }

    pub fn set_bool(&mut self, value: bool) {
        if self.component.set_bool(value) {
            self.after_edit();
        }
    }

    pub fn set_enum_selected(&mut self, index: usize) {
        if self.component.set_enum_index(index) {
            self.after_edit();
        }
    }

    pub fn set_multi_selection(&mut self, selections: &[bool]) {
        if self.component.set_multi_state(selections) {
            self.after_edit();
        }
    }
}
