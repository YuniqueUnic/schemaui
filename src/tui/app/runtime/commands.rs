//! Keyboard commands for editing, saving and leaving a form.

use anyhow::Result;
use crossterm::event::{KeyEvent, KeyEventKind};
use serde_json::Value;

use crate::tui::app::commands::Command;
use crate::tui::app::validation::{ValidationOutcome, validate_form};
use crate::tui::state::{FormCommand, FormEngine};

use super::{App, CompositeEditorOverlay, KeymapContext, Modal};

impl App {
    pub(super) fn dispatch_form_command(&mut self, command: FormCommand) {
        let mut engine = FormEngine::new(&mut self.form_state, &self.validator);
        if let Err(message) = engine.dispatch(command) {
            self.status.set_raw(&message);
        }
        self.validation_errors = self.form_state.error_count();
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        self.with_form_visibility(|app| app.dispatch_key(key))
    }

    fn dispatch_key(&mut self, key: KeyEvent) -> Result<()> {
        let contexts = match self.modal {
            Modal::Help { .. } => vec![KeymapContext::Help, KeymapContext::Default],
            Modal::Content { .. } => vec![KeymapContext::Content, KeymapContext::Default],
            Modal::Popup(_) => vec![KeymapContext::Popup, KeymapContext::Default],
            Modal::None => self.current_help_contexts(),
        };
        let command = self.keymap_store.command(&key, &contexts).cloned();
        match command {
            Some(Command::Leave) => {
                let dirty = self.form_state.is_dirty()
                    || self.overlay_stack.iter().any(CompositeEditorOverlay::dirty);
                self.leave_or_confirm(self.options.confirm_exit && dirty);
                return Ok(());
            }
            Some(Command::Quit) => {}
            _ => self.exit_armed = false,
        }
        match self.modal {
            Modal::Help { .. } => self.handle_help_overlay_key(&key),
            Modal::Content { .. } => self.handle_content_viewer_key(&key),
            Modal::Popup(_) => self.handle_popup_key(key),
            Modal::None => self.dispatch_editor_key(key, command, &contexts),
        }
        Ok(())
    }

    /// A configured draft must be written before this value counts as saved.
    pub(super) fn on_save(&mut self) {
        let Some(value) = self.run_validation(true) else {
            return;
        };
        if let Some(draft) = &self.draft
            && let Err(err) = draft.store.save(&value)
        {
            self.status
                .set_raw(format!("Not saved: draft not written: {err:#}"));
            return;
        }
        self.result = Some(value);
        self.form_state.mark_clean();
        let message = self
            .keymap_store
            .first_key(&Command::Quit, &[KeymapContext::Default])
            .map_or_else(
                || "Configuration saved.".into(),
                |key| format!("Configuration saved. Press {key} to exit."),
            );
        self.status.set_raw(message);
    }

    pub(super) fn on_exit(&mut self) {
        if let Some(value) = self.run_validation(true) {
            self.result = Some(value);
            self.form_state.mark_clean();
            self.exit_armed = false;
            self.should_quit = true;
        } else {
            self.leave_or_confirm(true);
        }
    }

    fn leave_or_confirm(&mut self, confirmation_needed: bool) {
        if confirmation_needed && !self.exit_armed {
            self.exit_armed = true;
            self.status.pending_exit();
        } else {
            self.should_quit = true;
        }
    }

    pub(super) fn run_validation(&mut self, announce: bool) -> Option<Value> {
        match validate_form(&mut self.form_state, &self.validator) {
            ValidationOutcome::Valid(value) => {
                self.global_errors.clear();
                self.validation_errors = 0;
                if announce {
                    self.status.validation_passed();
                }
                Some(value)
            }
            ValidationOutcome::Invalid {
                issues,
                global_errors,
            } => {
                self.global_errors = global_errors;
                self.validation_errors = issues;
                if announce {
                    self.status.issues_remaining(issues);
                }
                None
            }
            ValidationOutcome::BuildError { message } => {
                self.global_errors = vec![message.clone()];
                self.validation_errors = 1;
                self.status.set_raw(message);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::state::FormState;
    use crate::{
        draft::{DraftStore, SessionDraft},
        tui::{app::options::UiOptions, model::form_schema_from_ui_ast},
        ui_ast::build_ui_ast,
    };
    use crossterm::event::{KeyCode, KeyModifiers};
    use jsonschema::validator_for;
    use serde_json::json;

    fn app_with_single_field() -> App {
        let schema = json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"}
            }
        });
        let ast = build_ui_ast(&schema).expect("ui ast");
        let form_schema = form_schema_from_ui_ast(&ast);
        let form_state = FormState::from_schema(&form_schema);
        let validator = validator_for(&schema).expect("validator");
        App::new(form_state, validator, UiOptions::default())
    }

    #[test]
    fn failed_draft_write_keeps_edits_and_the_last_successful_save() {
        let ctrl = |ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL);
        let mut saved_app = app_with_single_field();
        saved_app
            .handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE))
            .unwrap();
        saved_app.handle_key(ctrl('s')).unwrap();
        let saved = saved_app.result.clone().expect("in-memory save");
        assert_eq!(
            saved_app.status.message(),
            "Configuration saved. Press Ctrl+Q to exit."
        );
        assert!(!saved_app.form_state.is_dirty() && !saved_app.exit_armed);

        let invalid_draft_path = std::env::current_exe().unwrap().join("draft.json");
        for (mut app, expected) in [(app_with_single_field(), None), (saved_app, Some(saved))] {
            app.set_draft(Some(SessionDraft {
                store: DraftStore::at(&invalid_draft_path),
                restored: false,
            }));
            app.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE))
                .unwrap();
            app.handle_key(ctrl('s')).unwrap();
            assert!(
                app.status
                    .message()
                    .starts_with("Not saved: draft not written: ")
            );
            assert!(app.form_state.is_dirty());
            assert_eq!(app.result, expected);

            app.handle_key(ctrl('c')).unwrap();
            assert!(app.exit_armed && !app.should_quit);
            app.handle_key(ctrl('c')).unwrap();
            assert!(app.should_quit);
            assert_eq!(app.result, expected);
        }
    }

    #[test]
    fn submit_revalidates_current_edits_after_a_leave_prompt() {
        let ctrl = |ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL);
        let mut clean = app_with_single_field();
        clean.handle_key(ctrl('c')).unwrap();
        assert!(clean.should_quit && clean.result.is_none());

        let mut dirty = app_with_single_field();
        dirty
            .handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE))
            .unwrap();
        dirty.handle_key(ctrl('c')).unwrap();
        assert!(dirty.exit_armed && !dirty.should_quit);
        dirty.handle_key(ctrl('q')).unwrap();
        assert!(dirty.should_quit && !dirty.exit_armed);
        assert_eq!(dirty.result, Some(json!({"name": "x"})));

        let mut invalid = app_with_single_field();
        invalid.options.confirm_exit = false;
        invalid.validator = validator_for(&json!(false)).unwrap();
        invalid.handle_key(ctrl('q')).unwrap();
        assert!(invalid.exit_armed && !invalid.should_quit && invalid.result.is_none());
        invalid.handle_key(ctrl('q')).unwrap();
        assert!(invalid.should_quit && invalid.result.is_none());
    }
}
