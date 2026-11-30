//! Rich-content rendering: the host boundary where schema-authored figures
//! and prose become displayable assets.
//!
//! The UI AST carries [`RichContent`] *sources* wherever the author declared
//! them (`x-content` on a node, `x-options` on an enum option). This module
//! walks that AST and produces the rendered counterpart of every declared
//! content, keyed by [`RichContentId`] so the same diagram declared twice is
//! rendered once. Hosts attach the map to their session payload
//! (`SessionResponse::rich`, the wasm `SessionBuild`, precompiled snapshots);
//! frontends look assets up by the id of the content they are rendering.
//!
//! Everything a frontend receives from here is sanitised or engine-rendered —
//! a schema is 半受信 input, and this is the one place that policy is
//! enforced, so no custom frontend has to re-implement it:
//!
//! - `mermaid` sources are rendered by the bundled Rust renderer and the
//!   output passes the same sanitiser as raw SVG (defence in depth);
//! - raw `svg` sources are rebuilt through an element/attribute whitelist;
//! - `markdown` sources are converted to HTML and passed through `ammonia`.
//!
//! The heavy lifting is feature-gated: without `rich` the sources still flow
//! through the AST and frontends fall back to showing them as text; without
//! `mermaid`, diagram entries are simply absent from the map (a capability
//! question, not an error), while parse failures of an author's source are
//! reported as `RichAsset::Failed` for the frontend to show next to the
//! source.

mod asset;
mod id;

#[cfg(feature = "rich")]
pub(crate) mod markdown;
#[cfg(feature = "mermaid")]
mod mermaid;
#[cfg(feature = "rich")]
pub(crate) mod sanitize;

pub use asset::{RenderedSvg, RichAsset, RichAssets};
pub use id::RichContentId;

use crate::ui_ast::{RichContent, UiAst, UiNode, UiNodeKind};

/// Which palette a diagram is rendered in. Deliberately two-valued: the
/// themes are the frontend's light/dark pair, not Mermaid's zoo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramTheme {
    Light,
    Dark,
}

/// Render one diagram on demand — the dynamic counterpart of
/// [`collect_assets`], served by the HTTP render route and the wasm binding.
///
/// The error carries the renderer's message (with its line/column hint) for
/// the author to read next to their source; an oversized source is rejected
/// here rather than trusted to the caller.
#[cfg(feature = "mermaid")]
pub fn render_diagram(source: &str, theme: DiagramTheme) -> Result<RenderedSvg, String> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(format!(
            "diagram source is {} bytes; the limit is {MAX_SOURCE_BYTES}",
            source.len()
        ));
    }
    mermaid::render_variant(source, theme)
}
/// Upper bound for one rich-content source, enforced where untrusted input
/// enters: the schema builder for authored content, the render endpoint for
/// user-typed diagrams. Generous enough for real diagrams, small enough that
/// a hostile schema cannot bloat a session payload on its own.
pub const MAX_SOURCE_BYTES: usize = 256 * 1024;

/// Render every rich content the AST declares, keyed by content id.
///
/// Deterministic and pure — same AST in, same assets out — which is what lets
/// the HTTP session, the wasm build and the precompiled snapshot all call
/// this one function and stay in lock-step. Content this build cannot render
/// (no `mermaid` feature, say) is left *absent* from the map: a capability
/// question the frontend answers from the data, distinct from
/// `RichAsset::Failed`, which reports an error in the author's source.
/// Returns `None` when nothing was declared at all, keeping the common
/// session free of an empty map.
pub fn collect_assets(ast: &UiAst) -> Option<RichAssets> {
    let mut assets = RichAssets::new();
    let mut contents = Vec::new();
    for node in &ast.roots {
        collect_node(node, &mut contents);
    }
    for content in contents {
        let id = RichContentId::of(content);
        if !assets.contains_key(&id)
            && let Some(asset) = render(content)
        {
            assets.insert(id, asset);
        }
    }
    (!assets.is_empty()).then_some(assets)
}

/// Select the rendering strategy once, before a native host schedules expensive
/// work. A fixed-palette request can only produce one renderable figure.
#[cfg(feature = "rich")]
#[derive(Clone, Copy)]
pub(crate) enum FigureRenderer {
    Svg,
    #[cfg(feature = "mermaid")]
    Diagram,
}

#[cfg(feature = "rich")]
pub(crate) enum FigureUnavailable {
    Markdown,
    #[cfg(not(feature = "mermaid"))]
    MissingMermaid,
}

#[cfg(feature = "rich")]
impl FigureRenderer {
    pub(crate) fn select(content: &RichContent) -> Result<Self, FigureUnavailable> {
        match content {
            RichContent::Svg { .. } => Ok(Self::Svg),
            #[cfg(feature = "mermaid")]
            RichContent::Mermaid { .. } => Ok(Self::Diagram),
            #[cfg(not(feature = "mermaid"))]
            RichContent::Mermaid { .. } => Err(FigureUnavailable::MissingMermaid),
            RichContent::Markdown { .. } => Err(FigureUnavailable::Markdown),
        }
    }

    pub(crate) fn render(self, source: &str, _theme: DiagramTheme) -> Result<RenderedSvg, String> {
        if source.len() > MAX_SOURCE_BYTES {
            return Err(format!("source exceeds {MAX_SOURCE_BYTES} bytes"));
        }
        match self {
            Self::Svg => sanitize::sanitize(source),
            #[cfg(feature = "mermaid")]
            Self::Diagram => mermaid::render_variant(source, _theme),
        }
    }

    fn session_asset(self, source: &str) -> Result<RichAsset, String> {
        let svg = self.render(source, DiagramTheme::Light)?;
        match self {
            Self::Svg => Ok(RichAsset::Svg { svg }),
            #[cfg(feature = "mermaid")]
            Self::Diagram => Ok(RichAsset::Diagram {
                light: svg,
                dark: self.render(source, DiagramTheme::Dark)?,
            }),
        }
    }
}

/// Render a session asset, leaving unsupported content absent from the map.
pub(crate) fn render(content: &RichContent) -> Option<RichAsset> {
    let source = content.source();
    if source.len() > MAX_SOURCE_BYTES {
        return Some(RichAsset::Failed {
            message: format!("source exceeds {MAX_SOURCE_BYTES} bytes"),
        });
    }
    #[cfg(feature = "rich")]
    match FigureRenderer::select(content) {
        Ok(figure) => Some(
            figure
                .session_asset(source)
                .unwrap_or_else(|message| RichAsset::Failed { message }),
        ),
        Err(FigureUnavailable::Markdown) => Some(markdown::asset(source)),
        #[cfg(not(feature = "mermaid"))]
        Err(FigureUnavailable::MissingMermaid) => None,
    }
    #[cfg(not(feature = "rich"))]
    None
}

/// Gather every content the AST declares, in walk order.
fn collect_node<'a>(node: &'a UiNode, out: &mut Vec<&'a RichContent>) {
    if let Some(content) = &node.content {
        out.push(content);
    }
    collect_kind(&node.kind, out);
}

fn collect_kind<'a>(kind: &'a UiNodeKind, out: &mut Vec<&'a RichContent>) {
    match kind {
        UiNodeKind::Field { enum_details, .. } => {
            if let Some(details) = enum_details {
                out.extend(details.iter().filter_map(|detail| detail.content.as_ref()));
            }
        }
        UiNodeKind::Array { item, .. } => collect_kind(item, out),
        UiNodeKind::KeyValue { template } => collect_kind(&template.value_kind, out),
        UiNodeKind::Composite { variants, .. } => {
            for variant in variants {
                collect_kind(&variant.node, out);
            }
        }
        UiNodeKind::Object { children, .. } => {
            for child in children {
                collect_node(child, out);
            }
        }
    }
}
