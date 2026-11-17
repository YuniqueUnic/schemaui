use crate::core::frontend::SessionOutcome;
use crate::draft::SessionDraft;
use crate::tui::model::FieldKind;
use crate::tui::state::FormState;
use crate::tui::view::{
    self, CompositeOverlay, HelpErrorRender, HelpOverlayPage, HelpOverlayRender,
    HelpShortcutRender, UiContext,
};
use anyhow::Result;
use crossterm::event::{self, Event, KeyEvent};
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
    popup: Option<AppPopup>,
    overlay_stack: Vec<CompositeEditorOverlay>,
    input_router: InputRouter,
    keymap_store: Arc<KeymapStore>,
    help_overlay: Option<HelpOverlayState>,
    draft: Option<SessionDraft>,
    content_viewer: Option<crate::tui::content::ContentViewer>,
    content_renderer: crate::tui::content::ContentRenderer,
}

struct HelpOverlayState {
    pages: Vec<HelpOverlayPage>,
    page: usize,
    viewport: Rect,
    shortcut_offset: usize,
    error_offset: usize,
}

#[cfg(all(test, feature = "json"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HelpOverlaySnapshot {
    pub total_shortcuts: usize,
    pub visible_shortcuts: usize,
    pub shortcut_offset: usize,
    pub error_offset: usize,
    pub visible_errors: usize,
    pub total_errors: usize,
    pub current_page: usize,
    pub total_pages: usize,
    pub summary: String,
}

impl App {
    pub fn new(form_state: FormState, validator: Validator, options: UiOptions) -> Self {
        let keymap_store = options.keymap_store.clone();
        let content_renderer = crate::tui::content::ContentRenderer::new(
            options.image_protocol,
            options.image_cell_size,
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
            popup: None,
            overlay_stack: Vec::new(),
            input_router: InputRouter::new(keymap_store.clone()),
            keymap_store,
            help_overlay: None,
            draft: None,
            content_viewer: None,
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

    pub fn run(&mut self) -> Result<SessionOutcome> {
        let mut terminal = TerminalGuard::new()?;
        let mut previous_area = None;
        let mut redraw = true;
        let mut previous_clock = None;
        while !self.should_quit {
            if deadline::has_passed(self.deadline, Instant::now()) {
                self.timed_out = true;
                break;
            }
            let clock = self
                .time_remaining()
                .map(|remaining| remaining.as_millis().div_ceil(1_000));
            let image_pending = self.help_overlay.is_none()
                && self
                    .content_viewer
                    .as_ref()
                    .is_some_and(|viewer| viewer.image_pending());
            if redraw || image_pending || clock != previous_clock {
                terminal.draw(|frame| {
                    let area = frame.area();
                    if previous_area.replace(area) != Some(area)
                        && let Some(viewer) = &mut self.content_viewer
                    {
                        viewer.invalidate_image();
                    }
                    self.draw(frame);
                })?;
                previous_clock = clock;
                redraw = false;
            }
            let image_pending = self.help_overlay.is_none()
                && self
                    .content_viewer
                    .as_ref()
                    .is_some_and(|viewer| viewer.image_pending());
            let wait = if image_pending {
                self.options.tick_rate.min(Duration::from_millis(16))
            } else {
                self.options.tick_rate
            };
            if !event::poll(wait)? {
                continue;
            }
            let content_was_open = self.content_viewer.is_some();
            match event::read()? {
                Event::Key(key) => {
                    self.handle_key(key)?;
                    redraw = true;
                }
                Event::Resize(width, height) => {
                    terminal.resize(Rect::new(0, 0, width, height))?;
                    if let Some(viewer) = &mut self.content_viewer {
                        viewer.invalidate_image();
                    }
                    redraw = true;
                }
                Event::Paste(text) => {
                    self.handle_paste(&text);
                    redraw = true;
                }
                Event::FocusGained => redraw = true,
                Event::FocusLost | Event::Mouse(_) => {}
            }
            if content_was_open && self.content_viewer.is_none() {
                terminal.clear_image()?;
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
    pub(crate) fn form_state_mut_for_test(&mut self) -> &mut FormState {
        &mut self.form_state
    }

    pub(crate) fn handle_key_for_test(&mut self, key: KeyEvent) -> Result<()> {
        self.handle_key(key)
    }

    pub(crate) fn toggle_help_overlay_for_test(&mut self, viewport: Rect) {
        self.toggle_help_overlay();
        self.refresh_help_overlay_pages(viewport);
    }

    pub(crate) fn current_help_text_for_test(&self) -> Option<String> {
        self.current_help_text()
    }

    pub(crate) fn help_overlay_snapshot_for_test(
        &mut self,
        viewport: Rect,
    ) -> Option<HelpOverlaySnapshot> {
        self.refresh_help_overlay_pages(viewport);
        let capacities = view::help_overlay_panel_capacities(viewport);
        let overlay = self.help_overlay.as_ref()?;
        let idx = overlay.page.min(overlay.pages.len().saturating_sub(1));
        let page = overlay.pages.get(idx)?;
        let visible_shortcuts = page
            .shortcuts
            .len()
            .saturating_sub(overlay.shortcut_offset)
            .min(capacities.shortcuts);
        Some(HelpOverlaySnapshot {
            total_shortcuts: page.shortcuts.len(),
            visible_shortcuts,
            shortcut_offset: overlay.shortcut_offset,
            error_offset: overlay.error_offset,
            visible_errors: page.errors.len(),
            total_errors: page.total_errors,
            current_page: page.current_page,
            total_pages: page.total_pages,
            summary: page.summary.clone(),
        })
    }
}
