use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph},
};

use crate::ui_ast::RichContent;

use super::{
    app::commands::Command,
    text::{countdown_label, wrap_preserving_spaces},
};

#[cfg(all(feature = "tui-images", not(target_arch = "wasm32")))]
mod images;
#[cfg(not(all(feature = "tui-images", not(target_arch = "wasm32"))))]
mod no_images;
#[cfg(not(all(feature = "tui-images", not(target_arch = "wasm32"))))]
use no_images as images;

pub(crate) use images::ContentRenderer;
use images::ImagePreview;

pub(crate) struct ContentItem {
    pub title: String,
    pub content: RichContent,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewerLayer {
    Active,
    Covered,
}

#[derive(Clone)]
pub(super) enum PreviewReason {
    Unsupported(String),
    #[cfg(all(feature = "tui-images", not(target_arch = "wasm32")))]
    Failed(String),
}

enum ContentMode {
    Source {
        scroll: usize,
        // Switching to source and back should preserve the current pan and zoom.
        resume: Option<Box<ImagePreview>>,
    },
    Image {
        preview: Box<ImagePreview>,
        source_scroll: usize,
    },
    Unavailable {
        reason: PreviewReason,
        scroll: usize,
    },
}

impl ContentMode {
    fn preview(item: &ContentItem, renderer: &mut ContentRenderer, source_scroll: usize) -> Self {
        match renderer.open(&item.content) {
            Ok(image) => Self::Image {
                preview: Box::new(image),
                source_scroll,
            },
            Err(reason) => Self::Unavailable {
                reason,
                scroll: source_scroll,
            },
        }
    }
}

pub(crate) struct ContentViewer {
    items: Vec<ContentItem>,
    selected: usize,
    mode: ContentMode,
    help: String,
    // Actual terminal geometry is supplied by the host on each frame.
    screen: Rect,
}

impl ContentViewer {
    pub fn new(items: Vec<ContentItem>, help: String, renderer: &mut ContentRenderer) -> Self {
        let mode = items
            .first()
            .map(|item| ContentMode::preview(item, renderer, 0))
            .unwrap_or_else(|| ContentMode::Unavailable {
                reason: PreviewReason::Unsupported("No content".into()),
                scroll: 0,
            });
        Self {
            items,
            selected: 0,
            mode,
            help,
            screen: Rect::default(),
        }
    }

    pub fn step(&mut self, delta: i32, renderer: &mut ContentRenderer) {
        if self.items.is_empty() {
            return;
        }
        self.selected =
            (self.selected as i64 + i64::from(delta)).rem_euclid(self.items.len() as i64) as usize;
        self.mode = match self.mode {
            ContentMode::Source { .. } => ContentMode::Source {
                scroll: 0,
                resume: None,
            },
            _ => ContentMode::preview(&self.items[self.selected], renderer, 0),
        };
    }

    pub fn has_frame(&self) -> bool {
        matches!(&self.mode, ContentMode::Image { preview: image, .. } if image.has_frame())
    }

    pub fn image_mut(&mut self) -> Option<&mut ImagePreview> {
        match &mut self.mode {
            ContentMode::Image { preview, .. } => Some(preview),
            _ => None,
        }
    }

    pub fn toggle_source(&mut self, renderer: &mut ContentRenderer) {
        let Some(item) = self.items.get(self.selected) else {
            return;
        };
        let source = ContentMode::Source {
            scroll: 0,
            resume: None,
        };
        self.mode = match std::mem::replace(&mut self.mode, source) {
            ContentMode::Image {
                preview: mut image,
                source_scroll,
            } => {
                image.hide();
                ContentMode::Source {
                    scroll: source_scroll,
                    resume: Some(image),
                }
            }
            ContentMode::Unavailable { scroll, .. } => ContentMode::Source {
                scroll,
                resume: None,
            },
            ContentMode::Source {
                resume: Some(preview),
                scroll,
            } => ContentMode::Image {
                preview,
                source_scroll: scroll,
            },
            ContentMode::Source {
                resume: None,
                scroll,
            } => ContentMode::preview(item, renderer, scroll),
        }
    }

    pub fn navigate(&mut self, action: Command) {
        if let ContentMode::Image { preview: image, .. } = &mut self.mode {
            image.navigate(action);
            return;
        }
        let area = self.layout(self.screen)[1];
        let height = usize::from(area.height.max(1));
        let max = self.source_lines(area).len().saturating_sub(height);
        let (ContentMode::Unavailable { scroll, .. } | ContentMode::Source { scroll, .. }) =
            &mut self.mode
        else {
            return;
        };
        match action {
            Command::ContentScroll {
                vertical: delta, ..
            } => *scroll = scroll.saturating_add_signed(delta as isize).min(max),
            Command::ContentPage { delta } => {
                *scroll = scroll
                    .saturating_add_signed((delta as isize).saturating_mul(height as isize))
                    .min(max)
            }
            Command::ContentHome => *scroll = 0,
            Command::ContentEnd => *scroll = max,
            _ => {}
        }
    }

    fn source_lines(&self, area: Rect) -> Vec<String> {
        self.items.get(self.selected).map_or_else(Vec::new, |item| {
            wrap_preserving_spaces(
                &item.content.display_source(),
                usize::from(area.width.max(1)),
            )
        })
    }

    fn layout(&self, screen: Rect) -> [Rect; 3] {
        let inner = Block::bordered().inner(screen);
        let rows = wrap_preserving_spaces(&self.help, usize::from(inner.width.max(1))).len();
        let footer = rows.min(usize::from(inner.height / 3)).min(6) as u16;
        Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(footer),
        ])
        .areas(inner)
    }

    /// Process image work and resize before drawing. Idle viewers need no timer.
    pub fn poll(&mut self, screen: Rect, layer: ViewerLayer) -> bool {
        let body = self.layout(screen)[1];
        let resized = self.screen != screen;
        self.screen = screen;
        if resized {
            let max = self
                .source_lines(body)
                .len()
                .saturating_sub(usize::from(body.height.max(1)));
            match &mut self.mode {
                ContentMode::Source { scroll, resume } => {
                    *scroll = (*scroll).min(max);
                    if let Some(preview) = resume {
                        preview.invalidate();
                    }
                }
                ContentMode::Image {
                    preview,
                    source_scroll,
                } => {
                    *source_scroll = (*source_scroll).min(max);
                    preview.invalidate();
                }
                ContentMode::Unavailable { scroll, .. } => *scroll = (*scroll).min(max),
            }
        }
        if let ContentMode::Image {
            preview,
            source_scroll,
        } = &mut self.mode
        {
            match preview.poll(screen, body, layer) {
                Ok(()) => return preview.pending(),
                Err(error) => {
                    self.mode = ContentMode::Unavailable {
                        reason: error,
                        scroll: *source_scroll,
                    }
                }
            }
        }
        false
    }

    /// Draw the text layer, also used underneath the help dialog.
    pub fn draw_text(&self, frame: &mut Frame<'_>, remaining: Option<Duration>) -> Rect {
        let screen = frame.area();
        frame.render_widget(Clear, screen);
        let Some(item) = self.items.get(self.selected) else {
            return Rect::default();
        };
        let title = format!(
            "{} · {}/{} · {}",
            item.title,
            self.selected + 1,
            self.items.len(),
            item.content.kind()
        );
        let mut block = Block::bordered()
            .title(title)
            .border_style(Style::default().fg(Color::Cyan));
        if let Some(time) = remaining {
            block = block.title_bottom(countdown_label(time));
        }
        frame.render_widget(block, screen);
        let [status, body, footer] = self.layout(screen);
        let (message, color, scroll) = match &self.mode {
            ContentMode::Image { preview, .. } => (preview.description(), Color::Cyan, None),
            ContentMode::Unavailable { reason, scroll } => match reason {
                PreviewReason::Unsupported(message) => {
                    (message.clone(), Color::Cyan, Some(*scroll))
                }
                #[cfg(all(feature = "tui-images", not(target_arch = "wasm32")))]
                PreviewReason::Failed(error) => (
                    format!("Preview failed: {error} · showing source"),
                    Color::Red,
                    Some(*scroll),
                ),
            },
            ContentMode::Source { scroll, .. } => (
                "Source · read-only; the original document is unchanged.".into(),
                Color::Cyan,
                Some(*scroll),
            ),
        };
        if let Some(scroll) = scroll {
            let lines: Vec<_> = self
                .source_lines(body)
                .into_iter()
                .skip(scroll)
                .take(usize::from(body.height))
                .map(Line::raw)
                .collect();
            frame.render_widget(Paragraph::new(lines), body);
        }
        for (text, area, color) in [(&message, status, color), (&self.help, footer, Color::Gray)] {
            let lines: Vec<_> = wrap_preserving_spaces(text, usize::from(area.width.max(1)))
                .into_iter()
                .map(Line::raw)
                .collect();
            frame.render_widget(
                Paragraph::new(lines).style(Style::default().fg(color)),
                area,
            );
        }
        body
    }

    pub fn draw(&self, frame: &mut Frame<'_>, remaining: Option<Duration>) {
        let body = self.draw_text(frame, remaining);
        if let ContentMode::Image { preview: image, .. } = &self.mode {
            image.draw(frame, body);
        }
    }
}
