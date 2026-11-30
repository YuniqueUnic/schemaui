//! Resolution of schema-authored images. Only native hosts can grant file and network access.
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[cfg(feature = "rich")]
use super::{DiagramTheme, FigureRenderer, FigureUnavailable, ImageData, RenderedSvg};
use super::{RichAsset, RichAssets, RichContentId};
#[cfg(not(feature = "rich"))]
use crate::ui_ast::RichContent;
use crate::ui_ast::UiAst;
use std::sync::Arc;

pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_IMAGE_SOURCE_BYTES: usize = MAX_IMAGE_BYTES * 3 + 1024;
#[cfg(feature = "rich")]
const SESSION_BYTES: usize = 32 * 1024 * 1024;
#[cfg(feature = "rich")]
const IMAGE_PIXELS: u64 = 16_000_000;
#[cfg(feature = "rich")]
const SESSION_PIXELS: u64 = 64_000_000;

/// Hosts with in-memory schemas default to data URLs. File-based callers supply the
/// directory of the schema, independently of any explicitly widened read boundary.
#[derive(Debug, Clone, Default)]
pub struct ImageOptions {
    pub schema_directory: Option<PathBuf>,
    pub asset_root: Option<PathBuf>,
    pub allow_remote: bool,
}

impl ImageOptions {
    /// Resolve relative names beside the named schema, including when that file is a symlink.
    pub fn from_schema_file(path: &Path) -> Self {
        let directory = path
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Self {
            schema_directory: Some(directory.to_owned()),
            ..Self::default()
        }
    }
}

#[cfg(any(feature = "rich", feature = "web"))]
mod sources;

#[cfg(all(feature = "rich", not(target_arch = "wasm32")))]
mod native;

/// Encoded raster bytes and the media type detected from those bytes.
#[derive(Debug, Clone)]
pub struct ImageBytes {
    pub mime: &'static str,
    pub bytes: Arc<[u8]>,
}

#[cfg(feature = "rich")]
impl ImageBytes {
    fn data_url(&self) -> String {
        use base64::{Engine, engine::general_purpose::STANDARD};
        format!("data:{};base64,{}", self.mime, STANDARD.encode(&self.bytes))
    }
}

#[cfg(feature = "rich")]
#[derive(Debug, Clone)]
pub(crate) struct Bitmap {
    pub encoded: ImageBytes,
    pub width: u32,
    pub height: u32,
}

#[cfg(feature = "rich")]
#[derive(Clone)]
pub(crate) enum ResolvedFigure {
    Svg(Arc<RenderedSvg>),
    Bitmap(Bitmap),
}

#[cfg(feature = "rich")]
pub(crate) struct ImageResolver {
    entries: BTreeMap<RichContentId, Result<ResolvedFigure, String>>,
    bytes_left: usize,
    pixels_left: u64,
    #[cfg(not(target_arch = "wasm32"))]
    native: native::NativeImages,
}

#[cfg(feature = "rich")]
impl ImageResolver {
    pub fn new(options: &ImageOptions) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = options;
        Self {
            entries: BTreeMap::new(),
            bytes_left: SESSION_BYTES,
            pixels_left: SESSION_PIXELS,
            #[cfg(not(target_arch = "wasm32"))]
            native: native::NativeImages::new(options),
        }
    }

    pub(crate) fn resolve(&mut self, src: &str) -> Result<ResolvedFigure, String> {
        let id = RichContentId::from_source("image", src);
        if let Some(result) = self.entries.get(&id) {
            return result.clone();
        }
        if self.entries.len() >= 256 {
            return Err("Session limit of 256 distinct images reached".into());
        }
        let result = self.load(src);
        self.entries.insert(id, result.clone());
        result
    }

    fn load(&mut self, src: &str) -> Result<ResolvedFigure, String> {
        if src.len() > MAX_IMAGE_SOURCE_BYTES {
            return Err("Image source exceeds its size limit".into());
        }
        let limit = self.bytes_left.min(MAX_IMAGE_BYTES);
        if limit == 0 {
            return Err("Session image byte limit reached".into());
        }
        let bytes = if is_data_url(src) {
            let url = data_url::DataUrl::process(src).map_err(|_| "Invalid image data URL")?;
            let mut bytes = Vec::new();
            url.decode(|chunk| {
                if chunk.len() > limit - bytes.len() {
                    return Err("limit");
                }
                bytes.extend_from_slice(chunk);
                Ok(())
            })
            .map_err(|_| "Invalid image data or image byte limit exceeded")?;
            bytes
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.native.read(src, limit)?
            }
            #[cfg(target_arch = "wasm32")]
            {
                return Err("In-memory images require a data URL or an inlined snapshot".into());
            }
        };
        self.bytes_left -= bytes.len();
        if let Ok(format) = image::guess_format(&bytes) {
            if !matches!(
                format,
                image::ImageFormat::Png
                    | image::ImageFormat::Jpeg
                    | image::ImageFormat::Gif
                    | image::ImageFormat::WebP
            ) {
                return Err("Unsupported image format; use PNG, JPEG, GIF, WebP or SVG".into());
            }
            use image::ImageDecoder;
            let mut reader = image::ImageReader::with_format(std::io::Cursor::new(&bytes), format);
            let mut limits = image::Limits::default();
            limits.max_alloc = Some(128 * 1024 * 1024);
            reader.limits(limits);
            let decoder = reader
                .into_decoder()
                .map_err(|error| format!("Invalid image: {error}"))?;
            let (width, height) = decoder.dimensions();
            let pixels = u64::from(width) * u64::from(height);
            if pixels == 0
                || pixels > IMAGE_PIXELS.min(self.pixels_left)
                || decoder.total_bytes() > 128 * 1024 * 1024
            {
                return Err("Image exceeds the per-image or session pixel limit".into());
            }
            image::DynamicImage::from_decoder(decoder)
                .map_err(|error| format!("Invalid image: {error}"))?;
            self.pixels_left -= pixels;
            return Ok(ResolvedFigure::Bitmap(Bitmap {
                encoded: ImageBytes {
                    mime: format.to_mime_type(),
                    bytes: bytes.into(),
                },
                width,
                height,
            }));
        }
        let source = std::str::from_utf8(&bytes)
            .map_err(|_| "Unsupported image format; use PNG, JPEG, GIF, WebP or SVG")?;
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        if !source.trim_start().starts_with('<') {
            return Err("Unsupported image format; use PNG, JPEG, GIF, WebP or SVG".into());
        }
        if bytes.len() > super::MAX_SOURCE_BYTES {
            return Err("SVG file exceeds the SVG source limit".into());
        }
        let svg = super::sanitize::sanitize(source)?;
        if let (Some(width), Some(height)) = (svg.width, svg.height) {
            let pixels = width.ceil() * height.ceil();
            if !pixels.is_finite()
                || width <= 0.0
                || height <= 0.0
                || pixels > IMAGE_PIXELS.min(self.pixels_left) as f64
            {
                return Err("SVG exceeds the per-image or session pixel limit".into());
            }
            self.pixels_left -= pixels as u64;
        }
        Ok(ResolvedFigure::Svg(Arc::new(svg)))
    }
}

#[cfg(any(feature = "rich", feature = "web", feature = "tui"))]
pub(crate) fn is_data_url(src: &str) -> bool {
    src.get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SessionAssets {
    pub rich: Option<RichAssets>,
    pub files: ImageFiles,
}

impl SessionAssets {
    pub fn build(ast: &UiAst, options: &ImageOptions) -> Self {
        #[cfg(feature = "rich")]
        let mut resolver = ImageResolver::new(options);
        #[cfg(not(feature = "rich"))]
        let _ = options;
        let mut session = Self::default();
        let mut rich = RichAssets::new();
        let mut contents = Vec::new();
        for node in &ast.roots {
            super::collect_node(node, &mut contents);
        }
        for content in contents {
            let id = RichContentId::of(content);
            if rich.contains_key(&id) {
                continue;
            }
            #[cfg(feature = "rich")]
            let asset = match FigureRenderer::select(content) {
                Ok(renderer) => {
                    let source = content.source();
                    let result = renderer
                        .render(source, DiagramTheme::Light, &mut resolver)
                        .and_then(|figure| match figure {
                            ResolvedFigure::Svg(svg) => {
                                let svg = (*svg).clone();
                                #[cfg(feature = "mermaid")]
                                if matches!(renderer, FigureRenderer::Diagram) {
                                    return Ok(RichAsset::Diagram {
                                        light: svg,
                                        dark: super::render_diagram(source, DiagramTheme::Dark)?,
                                    });
                                }
                                Ok(RichAsset::Svg { svg })
                            }
                            ResolvedFigure::Bitmap(bitmap) => {
                                let asset = RichAsset::Image {
                                    mime: bitmap.encoded.mime.into(),
                                    width: bitmap.width,
                                    height: bitmap.height,
                                    data: ImageData::Url(format!("/api/v1/assets/{}", id.0)),
                                };
                                session.files.insert(id.clone(), bitmap.encoded);
                                Ok(asset)
                            }
                        });
                    Some(result.unwrap_or_else(|message| RichAsset::Failed { message }))
                }
                Err(FigureUnavailable::Markdown)
                    if content.source().len() <= super::MAX_SOURCE_BYTES =>
                {
                    Some(super::markdown::asset(content.source()))
                }
                Err(FigureUnavailable::Markdown) => Some(RichAsset::Failed {
                    message: format!("source exceeds {} bytes", super::MAX_SOURCE_BYTES),
                }),
                #[cfg(not(feature = "mermaid"))]
                Err(FigureUnavailable::MissingMermaid) => None,
            };
            #[cfg(not(feature = "rich"))]
            let asset = match content {
                RichContent::Image { .. } => Some(RichAsset::Failed {
                    message: "Image rendering requires the rich feature".into(),
                }),
                _ if content.source().len() > super::MAX_SOURCE_BYTES => Some(RichAsset::Failed {
                    message: format!("source exceeds {} bytes", super::MAX_SOURCE_BYTES),
                }),
                _ => None,
            };
            if let Some(asset) = asset {
                rich.insert(id, asset);
            }
        }
        session.rich = (!rich.is_empty()).then_some(rich);
        session
    }

    pub fn into_inline(self) -> Option<RichAssets> {
        let mut rich = self.rich?;
        inline_assets(&mut rich, |id| self.files.get(id).cloned());
        Some(rich)
    }
}

pub(crate) type ImageFiles = BTreeMap<RichContentId, ImageBytes>;

pub(crate) fn inline_assets(
    rich: &mut RichAssets,
    lookup: impl Fn(&RichContentId) -> Option<ImageBytes>,
) {
    #[cfg(feature = "rich")]
    for (id, asset) in rich {
        if let RichAsset::Image { data, .. } = asset
            && matches!(data, ImageData::Url(_))
            && let Some(image) = lookup(id)
        {
            *data = ImageData::Inline(image.data_url());
        }
    }
    #[cfg(not(feature = "rich"))]
    let _ = (rich, lookup);
}

impl SessionAssets {
    /// Data URLs can be megabytes. Intern them before serialising the HTTP
    /// AST. The small source reference still uses the usual frontend hash.
    #[cfg(feature = "web")]
    pub fn for_web(ast: &mut UiAst, options: &ImageOptions) -> Self {
        let mut assets = Self::build(ast, options);
        if let Some(rich) = assets.rich.as_mut() {
            sources::rewrite(ast, |src| {
                if !is_data_url(src) {
                    return None;
                }
                let original = RichContentId::from_source("image", src);
                let reference = format!("embedded:{}", original.0);
                if let Some(mut asset) = rich.remove(&original) {
                    let id = RichContentId::from_source("image", &reference);
                    if let Some(image) = assets.files.remove(&original) {
                        if let RichAsset::Image { data, .. } = &mut asset {
                            *data = super::ImageData::Url(format!("/api/v1/assets/{}", id.0));
                        }
                        assets.files.insert(id.clone(), image);
                    }
                    rich.insert(id, asset);
                }
                Some(reference)
            });
        }
        assets
    }
}

/// File-based artifacts carry portable data URLs; unreadable images retain
/// their declared source and alt text for the native source viewer.
#[cfg(feature = "rich")]
pub(crate) fn embed_sources(ast: &mut UiAst, options: &ImageOptions) {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let mut resolver = ImageResolver::new(options);
    sources::rewrite(ast, |src| {
        Some(match resolver.resolve(src).ok()? {
            ResolvedFigure::Bitmap(bitmap) => bitmap.encoded.data_url(),
            ResolvedFigure::Svg(svg) => format!(
                "data:image/svg+xml;base64,{}",
                STANDARD.encode(svg.body.as_bytes())
            ),
        })
    });
}
