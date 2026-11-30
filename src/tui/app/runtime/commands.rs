//! Keyboard commands for editing, saving and leaving a form.

use anyhow::Result;
use crossterm::event::{KeyEvent, KeyEventKind};
use serde_json::Value;

use crate::tui::app::input::{AppCommand, CommandDispatch, KeyAction};
use crate::tui::app::validation::{ValidationOutcome, validate_form};
use crate::tui::state::{FormCommand, FormEngine};

use super::{App, CompositeEditorOverlay, Modal, PopupOwner};

impl App {
    fn dispatch_form_command(&mut self, command: FormCommand) {
        let mut engine = FormEngine::new(&mut self.form_state, &self.validator);
        if let Err(message) = engine.dispatch(command) {
            self.status.set_raw(&message);
        }
        self.validation_errors = self.form_state.error_count();
    }

    fn handle_app_command(&mut self, command: AppCommand) -> bool {
        match command {
            AppCommand::Save => {
                if self.overlay_depth() > 0 {
                    let _ = self.save_active_overlay();
                } else {
                    self.on_save();
                }
            }
            AppCommand::Quit => {
                if self.overlay_depth() > 0 {
                    self.request_overlay_exit();
                    return true;
                }
                self.on_exit();
            }
            AppCommand::ResetStatus => {
                self.status.ready();
            }
            AppCommand::ViewContent => {
                self.open_content_viewer();
                return true;
            }
            AppCommand::ShowHelp => {
                self.toggle_help_overlay();
                return true;
            }
            AppCommand::TogglePopup => {
                if self.try_open_popup(PopupOwner::Root) {
                    return true;
                }
            }
            AppCommand::EditComposite => {
                self.try_open_composite_editor();
            }
            AppCommand::ListAddEntry => {
                if self.handle_list_add_entry() {
                    return true;
                }
            }
            AppCommand::ListRemoveEntry => {
                if self.handle_list_remove_entry() {
                    return true;
                }
            }
            AppCommand::ListMove(delta) => {
                if self.handle_list_move_entry(delta) {
                    return true;
                }
            }
            AppCommand::ListSelect(delta) => {
                if self.handle_list_select_entry(delta) {
                    return true;
                }
            }
        }
        false
    }

    fn handle_field_input(&mut self, event: &KeyEvent) {
        if let Some(field) = self.form_state.focused_field_mut()
            && field.handle_key(event)
        {
            let pointer = field.schema.pointer.clone();
            self.status.editing(&field.schema.display_label());
            if self.options.auto_validate {
                self.dispatch_form_command(FormCommand::FieldEdited { pointer });
            }
        }
    }

    pub(super) fn handle_paste(&mut self, text: &str) {
        if !matches!(self.modal, Modal::None) {
            return;
        }
        if self.overlay_depth() > 0 {
            self.handle_overlay_paste(text);
        } else if let Some(field) = self.form_state.focused_field_mut()
            && field.paste(text)
        {
            let pointer = field.schema.pointer.clone();
            self.exit_armed = false;
            self.status.editing(&field.schema.display_label());
            if self.options.auto_validate {
                self.dispatch_form_command(FormCommand::FieldEdited { pointer });
            }
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        self.with_form_visibility(|app| app.dispatch_key(key))
    }

    fn dispatch_key(&mut self, key: KeyEvent) -> Result<()> {
        let action = self.input_router.classify(&key);
        match action {
            KeyAction::Leave => {
                let dirty = self.form_state.is_dirty()
                    || self.overlay_stack.iter().any(CompositeEditorOverlay::dirty);
                self.leave_or_confirm(self.options.confirm_exit && dirty);
                return Ok(());
            }
            KeyAction::Quit => {}
            _ => self.exit_armed = false,
        }

        match self.modal {
            Modal::Help { .. } => {
                self.handle_help_overlay_key(&key);
                return Ok(());
            }
            Modal::Content { .. } => {
                self.handle_content_viewer_key(&key);
                return Ok(());
            }
            Modal::Popup(_) => {
                self.handle_popup_key(key);
                return Ok(());
            }
            Modal::None => {}
        }
        if self.overlay_depth() > 0 {
            self.handle_composite_editor_key(key)?;
            return Ok(());
        }

        if self
            .form_state
            .focused_field()
            .is_some_and(|field| field.captures_key(&key))
        {
            self.handle_field_input(&key);
            return Ok(());
        }

        let dispatch = self.options.keymap.resolve(action);
        match dispatch {
            CommandDispatch::Form(command) => self.dispatch_form_command(command),
            CommandDispatch::App(command) => {
                if self.handle_app_command(command) {
                    return Ok(());
                }
            }
            CommandDispatch::Input(event) => {
                self.handle_field_input(&event);
            }
            CommandDispatch::None => {}
        }

        Ok(())
    }

    /// A configured draft must be written before this value counts as saved.
    fn on_save(&mut self) {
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
        self.status
            .set_raw("Configuration saved. Press Ctrl+Q to exit.");
    }

    fn on_exit(&mut self) {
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
