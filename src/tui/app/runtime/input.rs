use super::*;
use crate::tui::app::commands::Command;
use crate::tui::state::{FieldState, FormCommand, apply_command};

impl App {
    pub(super) fn dispatch_editor_key(&mut self, key: KeyEvent, command: Option<Command>) {
        use crate::tui::app::commands::{Command::*, FieldCommand};
        let Some(command) = command else {
            if let Some(edit) = crate::tui::app::keymap::literal(&key) {
                self.edit_focused(|field| field.edit_binding(edit, &key));
            }
            return;
        };
        let overlay = self.active_overlay().is_some();
        match command {
            Field { edit } => self.edit_focused(|field| field.edit_binding(edit, &key)),
            ToggleCheckbox => {
                self.edit_focused(|field| field.edit_binding(FieldCommand::ToggleCheckbox, &key))
            }
            Host { name } => self.run_host_command(&name),
            OverlayClose => {
                self.request_overlay_exit();
            }
            FieldStep { delta } => self.navigate(if delta < 0 {
                FormCommand::FocusPrevField
            } else {
                FormCommand::FocusNextField
            }),
            SectionStep { delta } => self.navigate(FormCommand::FocusNextSection(delta)),
            RootStep { delta } => self.navigate(FormCommand::FocusNextRoot(delta)),
            Save if overlay => {
                self.save_overlay_stack_to_root();
            }
            Save => {
                self.exit_armed = false;
                self.on_save();
            }
            Quit if overlay => {
                self.request_overlay_exit();
            }
            Quit => self.on_exit(),
            ResetStatus => {
                self.exit_armed = false;
                self.status.ready();
            }
            ShowHelp => self.toggle_help_overlay(),
            ViewContent => self.open_content_viewer(),
            TogglePopup => {
                self.try_open_popup(if overlay {
                    PopupOwner::Composite
                } else {
                    PopupOwner::Root
                });
            }
            EditComposite => {
                if let Some(editor) = self
                    .active_overlay_mut()
                    .filter(|editor| !editor.form_is_focused())
                {
                    editor.focus_form_first();
                } else {
                    self.try_open_composite_editor();
                }
            }
            ListAddEntry => {
                self.handle_list_add_entry();
            }
            ListRemoveEntry => {
                self.handle_list_remove_entry();
            }
            ListMove { delta } => {
                self.handle_list_move_entry(delta);
            }
            ListSelect { delta } => {
                self.handle_list_select_entry(delta);
            }
            OverlayEntryStep { delta } => {
                self.advance_overlay_entry(delta);
            }
            _ => {}
        }
    }

    fn navigate(&mut self, command: FormCommand) {
        if self.active_overlay().is_some() {
            if !self.handle_overlay_focus_command(&command)
                && let Some(editor) = self
                    .active_overlay_mut()
                    .filter(|editor| editor.form_is_focused())
            {
                editor.set_exit_armed(false);
                apply_command(editor.form_state_mut(), command);
                self.run_overlay_validation();
            }
        } else {
            self.dispatch_form_command(command);
            self.exit_armed = false;
        }
    }

    pub(super) fn edit_focused(&mut self, edit: impl FnOnce(&mut FieldState) -> bool) {
        let (form, parent) = if let Some(editor) = self.active_overlay_mut() {
            if !editor.form_is_focused() {
                return;
            }
            editor.set_exit_armed(false);
            let parent = editor.field_label().to_owned();
            (editor.form_state_mut(), Some(parent))
        } else {
            (&mut self.form_state, None)
        };
        let Some(field) = form.focused_field_mut() else {
            return;
        };
        if !edit(field) {
            return;
        }
        let pointer = field.schema.pointer.clone();
        let label = field.schema.display_label();
        if let Some(parent) = parent {
            self.status.editing(&format!("{parent} › {label}"));
            self.validate_overlay_field(pointer);
        } else {
            self.exit_armed = false;
            self.status.editing(&label);
            if self.options.auto_validate {
                self.dispatch_form_command(FormCommand::FieldEdited { pointer });
            }
        }
    }

    pub(super) fn handle_paste(&mut self, text: &str) {
        if matches!(self.modal, Modal::None) {
            self.edit_focused(|field| field.paste(text));
        }
    }
}
