use crate::tui::app::commands::FieldCommand;

use serde_json::Value;

use crate::tui::model::{FieldKind, FieldSchema};
use crate::tui::state::error::FieldCoercionError;
use crate::tui::state::field::convert::{array_to_string, array_value};

use super::{ComponentKind, FieldComponent};

#[derive(Debug, Clone)]
pub struct ArrayBufferComponent {
    buffer: String,
}

impl ArrayBufferComponent {
    pub fn new(schema: &FieldSchema) -> Self {
        let buffer = schema
            .default
            .as_ref()
            .and_then(|value| value.as_array())
            .map(|items| array_to_string(items))
            .unwrap_or_default();
        Self { buffer }
    }
}

impl FieldComponent for ArrayBufferComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::ArrayBuffer
    }

    fn display_value(&self, _schema: &FieldSchema) -> String {
        format!("[{}]", self.buffer.trim())
    }

    fn edit(&mut self, _schema: &FieldSchema, edit: FieldCommand) -> bool {
        match edit {
            FieldCommand::Insert(ch) => self.buffer.push(ch),
            FieldCommand::Backspace => {
                self.buffer.pop();
            }
            FieldCommand::Clear => self.buffer.clear(),
            _ => return false,
        }
        true
    }

    fn seed_value(&mut self, _schema: &FieldSchema, value: &Value) {
        if let Value::Array(items) = value {
            self.buffer = array_to_string(items);
        }
    }

    fn edit_buffer(&self) -> Option<&str> {
        Some(&self.buffer)
    }

    fn current_value(&self, schema: &FieldSchema) -> Result<Option<Value>, FieldCoercionError> {
        if let FieldKind::Array(inner) = &schema.kind {
            array_value(&self.buffer, inner.as_ref(), schema)
        } else {
            Ok(None)
        }
    }
}
