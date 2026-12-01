use crate::core::frontend::SessionOutcome;
use crate::draft::SessionDraft;
use crate::tui::model::FieldKind;
use crate::tui::state::FormState;
use crate::tui::view::{
    self, CompositeOverlay, HelpErrorRender, HelpOverlayPage, HelpOverlayRender,
    HelpShortcutRender, UiContext,
};
use anyhow::Result;
use crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use jsonschema::Validator;
use ratatui::layout::Rect;
use serde_json::Value;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use super::{
    deadline,
    input::InputRouter,
    keymap::{KeymapContext, KeymapStore},
    options::UiOptions,
    popup::PopupState,
    status::StatusLine,
    terminal::TerminalGuard,
};

mod commands;
mod content;
mod help;
mod list_ops;
mod modal;
use modal::Modal;
mod overlay;
mod popup;
mod rendering;

use overlay::CompositeEditorOverlay;

#[derive(Clone)]
pub(crate) enum PopupOwner {
    Root,
    Composite,
    /// Variant selector for composite list add_entry
    VariantSelector {
        target: list_ops::CollectionTarget,
    },
}

struct AppPopup {
    owner: PopupOwner,
    state: PopupState,
}

pub(crate) struct App {
    form_state: FormState,
    validator: Validator,
    options: UiOptions,
    session_title: Option<String>,
    status: StatusLine,
    global_errors: Vec<String>,
    validation_errors: usize,
    exit_armed: bool,
    should_quit: bool,
    result: Option<Value>,
    deadline: Option<Instant>,
    timed_out: bool,
    modal: Modal,
    overlay_stack: Vec<CompositeEditorOverlay>,
    input_router: InputRouter,
    keymap_store: Arc<KeymapStore>,
    draft: Option<SessionDraft>,
    content_renderer: crate::tui::content::ContentRenderer,
}

struct HelpOverlayState {
    pages: Vec<HelpOverlayPage>,
    page: usize,
    viewport: Rect,
    shortcut_offset: usize,
    error_offset: usize,
}

impl App {
    pub fn new(form_state: FormState, validator: Validator, options: UiOptions) -> Self {
        let keymap_store = options.keymap_store.clone();
        let content_renderer = crate::tui::content::ContentRenderer::new(
            options.image_protocol,
            options.image_cell_size,
            options.images.clone(),
        );
        Self {
            form_state,
            validator,
            options,
            session_title: None,
            status: StatusLine::new(),
            global_errors: Vec::new(),
            validation_errors: 0,
            exit_armed: false,
            should_quit: false,
            result: None,
            deadline: None,
            timed_out: false,
            modal: Modal::None,
            overlay_stack: Vec::new(),
            input_router: InputRouter::new(keymap_store.clone()),
            keymap_store,
            draft: None,
            content_renderer,
        }
    }

    pub fn set_session_title(&mut self, title: Option<String>) {
        self.session_title = title;
    }

    /// Checkpoint saves into `draft`, so an interrupted session can resume.
    ///
    /// Says so on the status line when the form opened on recovered answers:
    /// a user who sees fields already filled in is owed the reason, or they
    /// will assume the tool invented them.
    pub fn set_draft(&mut self, draft: Option<SessionDraft>) {
        if draft.as_ref().is_some_and(|draft| draft.restored) {
            self.status
                .set_raw("Restored an unfinished draft from a previous session.");
        }
        self.draft = draft;
    }

    /// Arm the session deadline. The loop below both enforces it and feeds the
    /// remaining time to the footer, so the countdown the user sees is the same
    /// clock that ends the session.
    pub fn set_deadline(&mut self, deadline: Option<Instant>) {
        self.deadline = deadline;
    }

    /// Time left before the deadline, or `None` when the session is unbounded.
    fn time_remaining(&self) -> Option<Duration> {
        deadline::remaining(self.deadline, Instant::now())
    }

    fn with_form_visibility<R>(&mut self, operation: impl FnOnce(&mut Self) -> R) -> R {
        self.form_state.begin_visibility_batch();
        if let Some(editor) = self.overlay_stack.last_mut() {
            editor.form_state_mut().begin_visibility_batch();
        }
        let result = operation(self);
        self.form_state.end_visibility_batch();
        // The operation may have pushed or popped the active overlay.
        for editor in &mut self.overlay_stack {
            editor.form_state_mut().end_visibility_batch();
        }
        result
    }

    pub(crate) fn prepare_frame(&mut self, area: Rect) -> bool {
        self.refresh_help_overlay_pages(area);
        self.modal.poll(area)
    }

    fn remaining_seconds(&self) -> Option<u128> {
        self.time_remaining()
            .map(|duration| duration.as_millis().div_ceil(1_000))
    }

    pub fn run(&mut self) -> Result<SessionOutcome> {
        let mut terminal = TerminalGuard::new()?;
        while !self.should_quit {
            if deadline::has_passed(self.deadline, Instant::now()) {
                self.timed_out = true;
                break;
            }
            let size = terminal.size()?;
            let area = Rect::new(0, 0, size.width, size.height);
            let image_pending = self.prepare_frame(area);
            if !matches!(&self.modal, Modal::Content { viewer, .. } if viewer.has_frame()) {
                terminal.clear_image()?;
            }
            let clock = self.remaining_seconds();
            terminal.draw(|frame| self.draw(frame))?;
            let wait = if image_pending {
                self.options.tick_rate.min(Duration::from_millis(16))
            } else {
                self.options.tick_rate
            };
            loop {
                if !event::poll(wait)? {
                    if image_pending
                        || self.remaining_seconds() != clock
                        || deadline::has_passed(self.deadline, Instant::now())
                    {
                        break;
                    }
                    continue;
                }
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_key(key)?,
                    Event::Resize(width, height) => {
                        terminal.resize(Rect::new(0, 0, width, height))?
                    }
                    Event::Paste(text) => self.with_form_visibility(|app| app.handle_paste(&text)),
                    Event::FocusGained => {}
                    _ => continue,
                }
                break;
            }
        }

        if self.timed_out {
            return Ok(SessionOutcome::TimedOut);
        }
        if let Some(value) = self.result.take() {
            Ok(SessionOutcome::Completed(value))
        } else {
            Ok(SessionOutcome::Cancelled)
        }
    }
}

#[cfg(all(test, feature = "json"))]
impl App {
    pub(crate) fn root_form_mut(&mut self) -> &mut FormState {
        &mut self.form_state
    }
}
