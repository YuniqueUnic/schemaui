use super::*;

impl App {
    pub(crate) fn draw(&mut self, frame: &mut ratatui::Frame<'_>) {
        let time_remaining = self.time_remaining();
        self.refresh_help_overlay_pages(frame.area());
        match &self.modal {
            Modal::Content(content) => {
                content.viewer.draw(frame, time_remaining);
                return;
            }
            Modal::Help {
                content: Some(content),
                panel,
            } => {
                content.viewer.draw_text(frame, time_remaining);
                if let Some(help) = panel.as_render() {
                    view::components::render_help_overlay(frame, help);
                }
                return;
            }
            _ => {}
        }
        let help = self.current_help_text();
        let form_dirty = self.form_state.is_dirty();

        let help_overlay_render = self.modal.help().and_then(HelpOverlayState::as_render);
        let popup = self.modal.popup().map(|popup| popup.state.as_render());
        if let Some(editor) = self.overlay_stack.last_mut() {
            let child = editor
                .form_state()
                .focused_field()
                .map(|field| field.schema.display_label())
                .unwrap_or_else(|| "<none>".to_string());
            let focus_label = Some(format!("{} › {}", editor.field_label(), child));
            let overlay_meta = CompositeOverlay {
                title: editor.title().to_string(),
                description: editor.description().cloned(),
                dirty: editor.form_state().is_dirty(),
                instructions: editor.instructions().to_string(),
                list_entries: editor.entry_tabs_entries().map(|entries| entries.to_vec()),
                list_selected: editor.entry_tabs_selected(),
                entry_label: editor.entry_tabs_label().map(|label| label.to_string()),
                level: editor.level(),
            };
            let overlay_form_state = editor.form_state_mut();
            view::draw(
                frame,
                &mut self.form_state,
                Some(overlay_form_state),
                UiContext {
                    status_message: self.status.message(),
                    dirty: form_dirty,
                    error_count: self.validation_errors,
                    help: help.as_deref(),
                    global_errors: &self.global_errors,
                    focus_label,
                    session_title: self.session_title.as_deref(),
                    popup,
                    composite_overlay: Some(overlay_meta),
                    help_overlay: help_overlay_render,
                    time_remaining,
                },
            );
            return;
        }

        let focus_label = self
            .form_state
            .focused_field()
            .map(|field| field.schema.display_label());

        view::draw(
            frame,
            &mut self.form_state,
            None,
            UiContext {
                status_message: self.status.message(),
                dirty: form_dirty,
                error_count: self.validation_errors,
                help: help.as_deref(),
                global_errors: &self.global_errors,
                focus_label,
                session_title: self.session_title.as_deref(),
                popup,
                composite_overlay: None,
                help_overlay: help_overlay_render,
                time_remaining,
            },
        );
    }
}

impl HelpOverlayState {
    fn as_render(&self) -> Option<HelpOverlayRender<'_>> {
        Some(HelpOverlayRender {
            page: self.pages.get(self.page)?,
            shortcut_offset: self.shortcut_offset,
            error_offset: self.error_offset,
        })
    }
}
