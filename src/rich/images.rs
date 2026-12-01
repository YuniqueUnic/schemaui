//! Resolution of schema-authored images. Only native hosts can grant file and network access.
#[cfg(feature = "rich")]
use crate::{rich::RenderedSvg, ui_ast::UiAst};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
mod assets;
pub(crate) use assets::SessionAssets;
#[cfg(feature = "web")]
pub(crate) use assets::{ImageFiles, inline_assets};
#[cfg(feature = "rich")]
pub(crate) mod resolver;
#[cfg(feature = "rich")]
pub(crate) use resolver::ImageResolver;
mod error;
#[cfg(feature = "web")]
mod web;
pub use error::{ImageDiagnostic, ImageError};
pub(crate) const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const MAX_IMAGE_SOURCE_BYTES: usize = MAX_IMAGE_BYTES * 3 + 1024;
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
pub(crate) mod native;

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

pub(crate) fn is_data_url(src: &str) -> bool {
    src.get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
}

/// File-based artifacts carry portable data URLs; unreadable images retain
/// their declared source and alt text for the native source viewer.
#[cfg(feature = "rich")]
pub(crate) fn embed_sources(ast: &mut UiAst, options: &ImageOptions) -> Vec<ImageDiagnostic> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let mut resolver = ImageResolver::new(options);
    let mut diagnostics = Vec::new();
    sources::rewrite(ast, |src| {
        let figure = match resolver.resolve(src) {
            Ok(figure) => figure,
            Err(error) => {
                diagnostics.push(ImageDiagnostic::new(src, error));
                return None;
            }
        };
        Some(match figure {
            ResolvedFigure::Bitmap(bitmap) => bitmap.encoded.data_url(),
            ResolvedFigure::Svg(svg) => format!(
                "data:image/svg+xml;base64,{}",
                STANDARD.encode(svg.body.as_bytes())
            ),
        })
    });
    diagnostics
}

/// Distinct image declarations in form order. Budget-limited exports resolve the
/// same images as live sessions when a form exceeds the aggregate limits.
pub(crate) fn declarations(
    ast: &crate::ui_ast::UiAst,
) -> impl Iterator<Item = (crate::rich::RichContentId, &str)> {
    let mut all = Vec::new();
    for node in &ast.roots {
        super::collect_node(node, &mut all);
    }
    let mut seen = std::collections::BTreeSet::new();
    all.into_iter().filter_map(move |content| {
        let crate::ui_ast::RichContent::Image { src, .. } = content else {
            return None;
        };
        let id = crate::rich::RichContentId::of(content);
        seen.insert(id.clone()).then_some((id, src.as_str()))
    })
}

#[cfg(not(feature = "rich"))]
pub(crate) fn unsupported_diagnostics(ast: &crate::ui_ast::UiAst) -> Vec<ImageDiagnostic> {
    declarations(ast)
        .map(|(_, src)| {
            ImageDiagnostic::new(
                src,
                ImageError::Unavailable {
                    message: "Image rendering requires the rich feature".into(),
                },
            )
        })
        .collect()
}

#[cfg(feature = "web")]
pub(crate) fn export_diagnostics(
    ast: &crate::ui_ast::UiAst,
    rich: Option<&crate::rich::RichAssets>,
) -> Vec<ImageDiagnostic> {
    use crate::rich::{ImageData, RichAsset};
    declarations(ast)
        .filter_map(|(id, source)| {
            let reason = match rich.and_then(|rich| rich.get(&id)) {
                Some(
                    RichAsset::Svg { .. }
                    | RichAsset::Image {
                        data: ImageData::Inline(_),
                        ..
                    },
                ) => return None,
                Some(RichAsset::Failed {
                    image_error: Some(reason),
                    ..
                }) => reason.clone(),
                Some(RichAsset::Failed { message, .. }) => ImageError::Unavailable {
                    message: message.clone(),
                },
                _ => ImageError::Unavailable {
                    message: "Session did not supply portable image data".into(),
                },
            };
            Some(ImageDiagnostic::new(source, reason))
        })
        .collect()
}
