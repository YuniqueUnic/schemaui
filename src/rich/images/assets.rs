#[cfg(not(feature = "rich"))]
use super::ImageError;
use super::{ImageBytes, ImageOptions};
#[cfg(feature = "rich")]
use crate::rich::{
    DiagramTheme, FigureRenderer, FigureUnavailable, ImageData,
    images::{ImageResolver, ResolvedFigure},
};
use crate::rich::{RichAsset, RichAssets, RichContentId};
#[cfg(not(feature = "rich"))]
use crate::ui_ast::RichContent;
use crate::ui_ast::UiAst;
use std::collections::BTreeMap;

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
            crate::rich::collect_node(node, &mut contents);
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
                                        dark: crate::rich::render_diagram(
                                            source,
                                            DiagramTheme::Dark,
                                        )?,
                                    });
                                }
                                Ok(RichAsset::Svg { svg })
                            }
                            ResolvedFigure::Bitmap(bitmap) => {
                                let asset = RichAsset::Image {
                                    mime: bitmap.encoded.mime.into(),
                                    width: bitmap.width,
                                    height: bitmap.height,
                                    // The Web session assigns its private URL after interning.
                                    // Offline callers inline the bytes from this table instead.
                                    data: ImageData::Url(String::new()),
                                };
                                session.files.insert(id.clone(), bitmap.encoded);
                                Ok(asset)
                            }
                        });
                    Some(result.unwrap_or_else(|error| RichAsset::Failed {
                        message: error.to_string(),
                        image_error: match error {
                            crate::rich::FigureError::Image(reason) => Some(reason),
                            crate::rich::FigureError::Render(_) => None,
                        },
                    }))
                }
                Err(FigureUnavailable::Markdown)
                    if content.source().len() <= crate::rich::MAX_SOURCE_BYTES =>
                {
                    Some(crate::rich::markdown::asset(content.source()))
                }
                Err(FigureUnavailable::Markdown) => Some(RichAsset::Failed {
                    image_error: None,
                    message: format!("source exceeds {} bytes", crate::rich::MAX_SOURCE_BYTES),
                }),
                #[cfg(not(feature = "mermaid"))]
                Err(FigureUnavailable::MissingMermaid) => None,
            };
            #[cfg(not(feature = "rich"))]
            let asset = match content {
                RichContent::Image { .. } => Some(RichAsset::Failed {
                    image_error: Some(ImageError::Unavailable {
                        message: "Image rendering requires the rich feature".into(),
                    }),
                    message: "Image rendering requires the rich feature".into(),
                }),
                _ if content.source().len() > crate::rich::MAX_SOURCE_BYTES => {
                    Some(RichAsset::Failed {
                        image_error: None,
                        message: format!("source exceeds {} bytes", crate::rich::MAX_SOURCE_BYTES),
                    })
                }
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
