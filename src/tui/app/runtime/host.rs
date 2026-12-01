use std::collections::BTreeSet;

use jsonschema::Validator;
use serde_json::Value;

use super::App;
use crate::tui::{
    app::commands::CommandOutcome,
    state::{FieldState, FormState},
};

impl App {
    pub(super) fn run_host_command(&mut self, name: &str) {
        let overlay = self.active_overlay();
        if overlay.is_some_and(|editor| !editor.form_is_focused()) {
            return;
        }
        let form = overlay.map_or(&self.form_state, |editor| editor.form_state());
        let Some(field) = form.focused_field() else {
            return;
        };
        let Some(handler) = self.options.hosts.get(name) else {
            self.status
                .set_raw(format!("Unregistered host command {name}"));
            return;
        };
        let current = form
            .value_at_field_path(&field.schema.path, [field])
            .ok()
            .flatten();
        let value = match handler(&field.schema.pointer, current.as_ref()) {
            CommandOutcome::Unchanged => return,
            CommandOutcome::Reject(reason) => {
                self.status.set_raw(reason);
                return;
            }
            CommandOutcome::Replace(value) => value,
        };
        if current.as_ref() == Some(&value) {
            return;
        }
        let overlay_validator = match overlay.map(|editor| editor.validator_clone()).transpose() {
            Ok(validator) => validator,
            Err(reason) => {
                self.status.set_raw(reason);
                return;
            }
        };
        let validator = overlay_validator.as_deref().unwrap_or(&self.validator);
        match replacement(form, field, &value, validator) {
            Ok(candidate) => self.edit_focused(|field| {
                *field = candidate;
                true
            }),
            Err(reason) => self.status.set_raw(reason),
        }
    }
}

fn replacement(
    form: &FormState,
    field: &FieldState,
    value: &Value,
    validator: &Validator,
) -> Result<FieldState, String> {
    let mut candidate = field.clone();
    candidate.seed_value(value);
    let encoded = candidate
        .current_value()
        .map_err(|error| error.to_string())?;
    // JSON permits 7 and 7.0 to represent the same number, including inside arrays.
    if encoded.as_ref() != Some(value)
        && !encoded.as_ref().is_some_and(|actual| {
            jsonschema::is_valid(&serde_json::json!({"const": value}), actual)
        })
    {
        return Err(format!(
            "{} cannot represent the supplied value",
            field.schema.display_label()
        ));
    }
    let (before, after) = form.preview_replacement(&field.schema.path, value);
    let prior: BTreeSet<_> = validator
        .iter_errors(&before)
        .map(|error| {
            (
                error.instance_path().to_string(),
                error.schema_path().to_string(),
                format!("{:?}", error.kind()),
            )
        })
        .collect();
    let pointer = &field.schema.pointer;
    for error in validator.iter_errors(&after) {
        let path = error.instance_path().to_string();
        if path == *pointer
            || path
                .strip_prefix(pointer)
                .is_some_and(|rest| rest.starts_with('/'))
            || !prior.contains(&(
                path,
                error.schema_path().to_string(),
                format!("{:?}", error.kind()),
            ))
        {
            return Err(error.to_string());
        }
    }
    candidate.after_edit();
    Ok(candidate)
}
