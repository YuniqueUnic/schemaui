use std::sync::Arc;

use ratatui::{
    Frame,
    layout::{Constraint, Margin, Rect, Size},
    style::{Color, Style},
    widgets::{Scrollbar, ScrollbarOrientation, ScrollbarState},
};
use ratatui_image::{Image, protocol::Protocol};

use crate::{
    tui::app::{
        commands::Command,
        options::{ImageCellSize, ImageProtocol},
        terminal::graphics::{GraphicsOutput, NativeProtocol},
    },
    ui_ast::RichContent,
};

use super::{PreviewReason, ViewerLayer};
use crate::rich::{FigureRenderer, FigureUnavailable};
use viewport::{ImageRegion, ImageViewport, ViewportAction};

mod raster_budget;
mod viewport;

mod raster;
mod worker;

use raster::RasterInput;
use worker::{ImageResult, ImageWork, ImageWorker, ImageWorkerClient};

const MAX_RASTER_EDGE: u32 = 8192;
const MAX_RASTER_PIXELS: u64 = 4_000_000;
const MAX_PENDING_VIEWPORT_ACTIONS: usize = 1024;
// ratatui-image 11.1 encodes Kitty placeholder coordinates with 297 diacritics.
const KITTY_VIEWPORT_EDGE: u16 = 297;

pub(crate) struct ContentRenderer {
    output: Result<GraphicsOutput, String>,
    images: crate::rich::ImageOptions,
    worker: Option<Result<ImageWorker, String>>,
}

impl ContentRenderer {
    pub fn new(
        protocol: ImageProtocol,
        cell_size: Option<ImageCellSize>,
        images: crate::rich::ImageOptions,
    ) -> Self {
        Self {
            images,
            output: GraphicsOutput::detect(protocol, cell_size),
            worker: None,
        }
    }

    pub(super) fn open(&mut self, content: &RichContent) -> Result<ImagePreview, PreviewReason> {
        let renderer = FigureRenderer::select(content).map_err(|reason| {
            PreviewReason::Unsupported(
                match reason {
                    FigureUnavailable::Markdown => "Markdown is shown as source in the terminal.",
                    #[cfg(not(feature = "mermaid"))]
                    FigureUnavailable::MissingMermaid => {
                        "Mermaid preview requires the `mermaid` feature; showing source."
                    }
                }
                .into(),
            )
        })?;
        let output = *self
            .output
            .as_ref()
            .map_err(|message| PreviewReason::Unsupported(message.clone()))?;
        output.cell_size().map_err(PreviewReason::Unsupported)?;
        let worker = self
            .worker
            .get_or_insert_with(|| ImageWorker::new(self.images.clone()))
            .as_ref()
            .map_err(|error| PreviewReason::Failed(error.clone()))?
            .client();
        Ok(ImagePreview {
            renderer,
            source: Arc::from(content.source()),
            viewport: None,
            geometry: None,
            deferred: Vec::new(),
            output,
            worker,
            target: None,
            state: ImageState::Unprepared,
        })
    }
}

#[derive(Clone, PartialEq)]
struct ImageTarget {
    viewport: ImageViewport,
    frame: Rect,
}

struct EncodedFrame {
    region: ImageRegion,
    protocol: Protocol,
}

enum ImageState {
    Unprepared,
    Idle,
    Preparing {
        id: u64,
    },
    Rendering {
        id: u64,
        previous: Option<EncodedFrame>,
    },
    Ready(EncodedFrame),
    Failed(PreviewReason),
}

pub(crate) struct ImagePreview {
    renderer: FigureRenderer,
    source: Arc<str>,
    viewport: Option<ImageViewport>,
    geometry: Option<(Size, ImageCellSize)>,
    deferred: Vec<ViewportAction>,
    output: GraphicsOutput,
    worker: ImageWorkerClient,
    target: Option<ImageTarget>,
    state: ImageState,
}

impl Drop for ImagePreview {
    fn drop(&mut self) {
        self.suspend();
    }
}

impl ImagePreview {
    pub fn has_frame(&self) -> bool {
        matches!(
            self.state,
            ImageState::Ready(_)
                | ImageState::Rendering {
                    previous: Some(_),
                    ..
                }
        )
    }

    pub fn pending(&self) -> bool {
        matches!(
            self.state,
            ImageState::Preparing { .. } | ImageState::Rendering { .. }
        )
    }

    pub fn description(&self) -> String {
        let scale = self
            .viewport
            .as_ref()
            .map_or_else(|| "fit".into(), ImageViewport::description);
        format!(
            "{} · native {} pixels · {} · i/o zoom · f fit · arrows pan",
            if self.pending() {
                "Rendering"
            } else {
                "Preview"
            },
            self.output.protocol,
            scale
        )
    }

    pub fn navigate(&mut self, action: Command) {
        let movement = match action {
            Command::ContentScroll {
                horizontal: x,
                vertical: y,
            } => ViewportAction::Pan(x, y, false),
            Command::ContentPage { delta: y } => ViewportAction::Pan(0, y, true),
            Command::ContentZoom { delta } => ViewportAction::Zoom(delta),
            Command::ContentFit => ViewportAction::Fit,
            Command::ContentHome => ViewportAction::Home,
            Command::ContentEnd => ViewportAction::End,
            _ => return,
        };
        self.apply(movement);
    }

    fn apply(&mut self, action: ViewportAction) {
        if let Some(viewport) = &mut self.viewport {
            action.apply(viewport);
        } else if !matches!(self.state, ImageState::Failed(_)) {
            // Dimensions arrive before encoding. Until then, preserve order,
            // including resize: pan and zoom are not interchangeable.
            if self.deferred.len() < MAX_PENDING_VIEWPORT_ACTIONS {
                self.deferred.push(action);
            } else {
                self.suspend();
                self.deferred.clear();
                self.state = ImageState::Failed(PreviewReason::Failed(
                    "Too many viewport actions before image dimensions were ready; reopen the preview"
                        .into(),
                ));
            }
        }
    }

    // The terminal removes Kitty data while another modal or the source is on
    // screen. That protocol transmits an encoded frame only once.
    pub fn hide(&mut self) {
        self.suspend();
        if self.output.protocol == NativeProtocol::Kitty {
            self.invalidate();
        }
    }

    fn suspend(&mut self) {
        match self.state {
            ImageState::Preparing { id } => {
                self.worker.cancel(id);
                self.state = ImageState::Unprepared;
            }
            ImageState::Rendering { id, .. } => {
                self.worker.cancel(id);
                if let ImageState::Rendering {
                    previous: Some(frame),
                    ..
                } = std::mem::replace(&mut self.state, ImageState::Idle)
                {
                    self.state = ImageState::Ready(frame);
                }
                self.target = None;
            }
            _ => {}
        }
    }

    pub fn invalidate(&mut self) {
        // Preparation is independent of terminal geometry.
        if self.viewport.is_some() {
            self.suspend();
            self.target = None;
            self.state = ImageState::Idle;
        }
    }

    pub(super) fn poll(
        &mut self,
        screen: Rect,
        area: Rect,
        layer: ViewerLayer,
    ) -> Result<(), PreviewReason> {
        let geometry = self.output.cell_size().and_then(|cell| {
            self.bounded_viewport(area.inner(Margin::new(1, 1)), cell)
                .map(|viewport| (viewport, cell))
        });
        let (viewport, cell) = match geometry {
            Ok(geometry) => geometry,
            Err(error) => {
                self.suspend();
                return Err(PreviewReason::Failed(error));
            }
        };
        if viewport.is_empty() {
            self.suspend();
            return Ok(());
        }
        let available = viewport.as_size();
        if self.geometry != Some((available, cell)) {
            self.apply(ViewportAction::Resize(available, cell));
            self.geometry = Some((available, cell));
        }
        // Help has already released the previous transmission. Keep its viewer
        // resized, and defer raster/encoding work until pixels can be shown.
        if layer == ViewerLayer::Covered {
            return Ok(());
        }
        if let Some(image) = &self.viewport
            && self
                .target
                .as_ref()
                .is_some_and(|target| target.viewport != *image || target.frame != screen)
        {
            self.suspend();
        }
        self.receive(available, cell);
        if let ImageState::Failed(error) = &self.state {
            return Err(error.clone());
        }
        if let Some(image) = &self.viewport {
            let target = ImageTarget {
                viewport: image.clone(),
                frame: screen,
            };
            if self.target.as_ref() != Some(&target) {
                self.suspend();
                let previous = match std::mem::replace(&mut self.state, ImageState::Idle) {
                    ImageState::Ready(previous) => Some(previous),
                    _ => None,
                };
                let id = self.worker.submit(ImageWork::Render(RasterInput {
                    viewport: target.viewport.clone(),
                    available,
                    cell,
                    output: self.output,
                }));
                self.target = Some(target);
                self.state = ImageState::Rendering { id, previous };
            }
        } else if matches!(self.state, ImageState::Unprepared) {
            let id = self
                .worker
                .submit(ImageWork::Prepare(self.renderer, self.source.clone()));
            self.state = ImageState::Preparing { id };
        }
        Ok(())
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect) {
        let (Some((available, _)), Some(image)) = (self.geometry, &self.viewport) else {
            return;
        };
        if area.inner(Margin::new(1, 1)).is_empty() {
            return;
        }
        let viewport = area
            .inner(Margin::new(1, 1))
            .centered(
                Constraint::Length(available.width),
                Constraint::Length(available.height),
            )
            .centered(
                Constraint::Length(image.available().width),
                Constraint::Length(image.available().height),
            );
        let encoded = match &self.state {
            ImageState::Ready(encoded) => Some(encoded),
            ImageState::Rendering { previous, .. } => previous.as_ref(),
            _ => None,
        };
        if let Some(encoded) = encoded {
            let image_area = viewport.centered(
                Constraint::Length(encoded.region.size.width),
                Constraint::Length(encoded.region.size.height),
            );
            self.output.arm_cleanup();
            frame.render_widget(Image::new(&encoded.protocol), image_area);
        }
        let region = image.region();
        for (maximum, position, visible, orientation) in [
            (
                region.max_x,
                region.x,
                viewport.width,
                ScrollbarOrientation::HorizontalBottom,
            ),
            (
                region.max_y,
                region.y,
                viewport.height,
                ScrollbarOrientation::VerticalRight,
            ),
        ] {
            if maximum > 0.0 {
                let mut state = ScrollbarState::new(maximum.ceil() as usize + 1)
                    .position(position.round() as usize)
                    .viewport_content_length(usize::from(visible));
                frame.render_stateful_widget(
                    Scrollbar::new(orientation)
                        .begin_symbol(None)
                        .end_symbol(None)
                        .thumb_style(Style::default().fg(Color::Cyan)),
                    area,
                    &mut state,
                );
            }
        }
    }

    fn receive(&mut self, available: Size, cell: ImageCellSize) {
        let (ImageState::Preparing { id } | ImageState::Rendering { id, .. }) = self.state else {
            return;
        };
        let Some(result) = self.worker.take(id) else {
            return;
        };
        self.state = match result {
            Ok(ImageResult::Prepared(width, height)) => {
                let mut viewport = ImageViewport::new(width, height, cell);
                for action in self.deferred.drain(..) {
                    action.apply(&mut viewport);
                }
                viewport.resize(available, cell);
                self.viewport = Some(viewport);
                ImageState::Idle
            }
            Ok(ImageResult::Rendered(output)) => {
                if let Some(viewport) = &mut self.viewport {
                    viewport.resize(output.available, cell);
                    if let Some(target) = &mut self.target {
                        target.viewport = viewport.clone();
                    }
                }
                ImageState::Ready(EncodedFrame {
                    region: output.region,
                    protocol: output.protocol,
                })
            }
            Err(error) => ImageState::Failed(error),
        };
    }

    fn bounded_viewport(&self, area: Rect, cell: ImageCellSize) -> Result<Rect, String> {
        if area.is_empty() {
            return Ok(area);
        }
        let coordinate_limit = if self.output.protocol == NativeProtocol::Kitty {
            KITTY_VIEWPORT_EDGE
        } else {
            u16::MAX
        };
        let mut width = area
            .width
            .min(coordinate_limit)
            .min((MAX_RASTER_EDGE / u32::from(cell.width())) as u16);
        let mut height = area
            .height
            .min(coordinate_limit)
            .min((MAX_RASTER_EDGE / u32::from(cell.height())) as u16);
        let cell_pixels = u64::from(cell.width()) * u64::from(cell.height());
        let limit = MAX_RASTER_PIXELS.min(raster_budget::pixel_limit(
            self.output.protocol,
            self.output.is_tmux,
        ));
        if width == 0 || height == 0 || cell_pixels > limit {
            return Err("Terminal cell pixels exceed native preview limits; use source".into());
        }
        let pixels = u64::from(width) * u64::from(height) * cell_pixels;
        if pixels > limit {
            // Keep native pixel density; reduce the visible region, not image resolution.
            let ratio = (limit as f64 / pixels as f64).sqrt();
            width = (f64::from(width) * ratio).floor().max(1.0) as u16;
            height = (f64::from(height) * ratio).floor().max(1.0) as u16;
            let cells = limit / cell_pixels;
            width = u64::from(width).min(cells) as u16;
            height = u64::from(height).min(cells / u64::from(width)) as u16;
        }
        Ok(area.centered(Constraint::Length(width), Constraint::Length(height)))
    }
}
