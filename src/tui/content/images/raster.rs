use std::sync::Arc;

use image::{DynamicImage, RgbaImage};
use ratatui::layout::Size;
use ratatui_image::protocol::{Protocol, iterm2::Iterm2, kitty::Kitty, sixel::Sixel};
use resvg::{tiny_skia, usvg};

use crate::{rich::RichAsset, tui::app::options::ImageCellSize};

use super::{
    GraphicsOutput, NativeProtocol,
    raster_budget::{self, RasterError},
    viewport::{ImageRegion, ImageViewport},
};

pub(super) struct RasterInput {
    pub viewport: ImageViewport,
    pub available: Size,
    pub cell: ImageCellSize,
    pub output: GraphicsOutput,
}

pub(super) struct RasterOutput {
    pub available: Size,
    pub region: ImageRegion,
    pub protocol: Protocol,
}

enum RasterSource {
    Vector(usvg::Tree),
}

impl RasterSource {
    fn pixel_size(&self) -> (f32, f32) {
        match self {
            Self::Vector(tree) => (tree.size().width(), tree.size().height()),
        }
    }

    fn check(
        &self,
        size: tiny_skia::IntSize,
        transform: tiny_skia::Transform,
        output: GraphicsOutput,
    ) -> Result<(), RasterError> {
        match self {
            Self::Vector(tree) => {
                raster_budget::check(tree, size, transform, output.protocol, output.is_tmux)
            }
        }
    }

    fn paint(&self, transform: tiny_skia::Transform, pixels: &mut tiny_skia::Pixmap) {
        pixels.fill(tiny_skia::Color::WHITE);
        match self {
            Self::Vector(tree) => resvg::render(tree, transform, &mut pixels.as_mut()),
        }
    }
}

#[derive(Default)]
pub(super) struct Rasterizer {
    fonts: Option<Arc<usvg::fontdb::Database>>,
    source: Option<RasterSource>,
}

impl Rasterizer {
    pub fn prepare(
        &mut self,
        asset: RichAsset,
        current: &impl Fn() -> bool,
    ) -> Result<Option<(f32, f32)>, String> {
        self.source = self.parse(asset, current)?;
        Ok(self.source.as_ref().map(RasterSource::pixel_size))
    }

    pub fn render(
        &self,
        input: RasterInput,
        current: &impl Fn() -> bool,
    ) -> Result<Option<RasterOutput>, String> {
        let source = self.source.as_ref().ok_or("No prepared image to render")?;
        let mut available = input.available;
        let (region, width, height, transform) = loop {
            if !current() {
                return Ok(None);
            }
            // Each candidate starts from the UI's center, not a rejected larger area's clamp.
            let mut viewport = input.viewport.clone();
            viewport.resize(available, input.cell);
            let region = viewport.region();
            let width = u32::from(region.size.width) * u32::from(input.cell.width());
            let height = u32::from(region.size.height) * u32::from(input.cell.height());
            let raster_size = tiny_skia::IntSize::from_wh(width, height)
                .ok_or("Native image viewport is empty")?;
            let scale = (region.scale * f64::from(input.cell.width())) as f32;
            let transform = tiny_skia::Transform::from_row(
                scale,
                0.0,
                0.0,
                scale,
                (-region.x * f64::from(input.cell.width())) as f32,
                (-region.y * f64::from(input.cell.height())) as f32,
            );
            match source.check(raster_size, transform, input.output) {
                Ok(()) => break (region, width, height, transform),
                Err(RasterError::Budget) if viewport.reduce_area() => {
                    available = viewport.available();
                }
                Err(error) => return Err(error.to_string()),
            }
        };
        if !current() {
            return Ok(None);
        }
        let mut pixmap =
            tiny_skia::Pixmap::new(width, height).ok_or("cannot allocate image viewport raster")?;
        source.paint(transform, &mut pixmap);
        if !current() {
            return Ok(None);
        }
        let rgba = RgbaImage::from_raw(width, height, pixmap.take_demultiplied())
            .ok_or("cannot use image viewport RGBA buffer")?;
        if !current() {
            return Ok(None);
        }
        let image = DynamicImage::ImageRgba8(rgba);
        let protocol = match input.output.protocol {
            NativeProtocol::Kitty => Kitty::new(
                image,
                region.size,
                input.output.kitty_id,
                input.output.is_tmux,
                true,
            )
            .map(Protocol::Kitty),
            NativeProtocol::Iterm2 => {
                Iterm2::new(image, region.size, input.output.is_tmux).map(Protocol::ITerm2)
            }
            NativeProtocol::Sixel => Sixel::new(image, region.size, false).map(Protocol::Sixel),
        }
        .map_err(|error| format!("image encoding: {error}"))?;
        Ok(current().then_some(RasterOutput {
            available,
            region,
            protocol,
        }))
    }

    fn parse(
        &mut self,
        asset: RichAsset,
        current: &impl Fn() -> bool,
    ) -> Result<Option<RasterSource>, String> {
        let svg = match asset {
            RichAsset::Svg { svg } | RichAsset::Diagram { light: svg, .. } => svg,
            RichAsset::Failed { message } => return Err(message),
            RichAsset::Html { .. } => return Err("Markdown is displayed as source".into()),
        };
        if !current() {
            return Ok(None);
        }
        let fonts = self.fonts.get_or_insert_with(|| {
            let mut fonts = usvg::fontdb::Database::new();
            fonts.load_system_fonts();
            let family = fonts
                .faces()
                .find_map(|face| face.families.first().map(|family| family.0.clone()));
            if let Some(family) = family {
                if fonts
                    .query(&usvg::fontdb::Query {
                        families: &[usvg::fontdb::Family::Serif],
                        ..Default::default()
                    })
                    .is_none()
                {
                    fonts.set_serif_family(family.clone());
                }
                if fonts
                    .query(&usvg::fontdb::Query {
                        families: &[usvg::fontdb::Family::SansSerif],
                        ..Default::default()
                    })
                    .is_none()
                {
                    fonts.set_sans_serif_family(family);
                }
            }
            Arc::new(fonts)
        });
        if !current() {
            return Ok(None);
        }
        if fonts.faces().next().is_none() && svg.body.contains("<text") {
            return Err("no system fonts are available for SVG labels; use source".into());
        }
        let options = usvg::Options {
            fontdb: fonts.clone(),
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_string: Box::new(|_, _| None),
                resolve_data: Box::new(|_, _, _| None),
            },
            max_depth: 128,
            ..Default::default()
        };
        let tree = usvg::Tree::from_str(&svg.body, &options)
            .map_err(|error| format!("SVG rasterisation: {error}"))?;
        Ok(Some(RasterSource::Vector(tree)))
    }
}
