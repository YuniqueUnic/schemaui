use super::{API_VERSION, SessionResponse, capabilities, remaining_ms};
use crate::{
    draft::SessionDraft,
    io::{DocumentFormat, input::schema_with_defaults},
    precompile::UiArtifactBundle,
    rich::{ImageOptions, RichAssets, images::SessionAssets},
    schema::metadata::root_schema_header,
    ui_ast::{UiAst, UiAstBundle, UiLayout, build_ui_ast_bundle},
    web::{
        assets::{EmbeddedAssets, FilesystemAssets, WebAssetProvider, with_session_images},
        theme::Theme,
    },
};
use anyhow::Result;
use serde_json::{Map, Value};
use std::{
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Instant,
};
pub struct WebSessionBuilder {
    images: ImageOptions,
    schema: Value,
    defaults: Option<Value>,
    title: Option<String>,
    description: Option<String>,
    asset_provider: Arc<dyn WebAssetProvider>,
    ui_bundle: Option<UiAstBundle>,
    ui_artifact_bundle: Option<UiArtifactBundle>,
    deadline: Option<Instant>,
    theme: Option<Theme>,
    draft: Option<SessionDraft>,
}

impl WebSessionBuilder {
    pub fn new(schema: Value) -> Self {
        Self {
            schema,
            images: ImageOptions::default(),
            defaults: None,
            title: None,
            description: None,
            #[allow(clippy::default_constructed_unit_structs)]
            asset_provider: Arc::new(EmbeddedAssets::default()),
            ui_bundle: None,
            ui_artifact_bundle: None,
            deadline: None,
            theme: None,
            draft: None,
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_initial_data(mut self, data: Value) -> Self {
        self.defaults = Some(data);
        self
    }

    pub fn with_images(mut self, images: ImageOptions) -> Self {
        self.images = images;
        self
    }

    pub fn with_asset_provider(mut self, provider: Arc<dyn WebAssetProvider>) -> Self {
        self.asset_provider = provider;
        self
    }

    pub fn with_filesystem_assets<P: Into<PathBuf>>(mut self, root: P) -> Self {
        self.asset_provider = Arc::new(FilesystemAssets::new(root));
        self
    }

    /// Provide a prepared UiAst for this schema.
    pub fn with_ui_ast(mut self, ast: UiAst) -> Self {
        self.ui_bundle = Some(UiAstBundle::from_ui_ast(ast));
        self
    }

    /// Provide a prepared bundle of shared UI artifacts for this schema.
    pub fn with_ui_bundle(mut self, bundle: UiAstBundle) -> Self {
        self.ui_bundle = Some(bundle);
        self
    }

    /// Provide a prepared UI artifact bundle.
    pub fn with_ui_artifact_bundle(mut self, bundle: UiArtifactBundle) -> Self {
        self.ui_artifact_bundle = Some(bundle);
        self
    }

    /// Stop the session at `deadline`, reporting [`SessionOutcome::TimedOut`].
    pub fn with_deadline(mut self, deadline: Option<Instant>) -> Self {
        self.deadline = deadline;
        self
    }

    /// Serve `theme` alongside the built-in stylesheet.
    pub fn with_theme(mut self, theme: Option<Theme>) -> Self {
        self.theme = theme;
        self
    }

    /// Persist saves to `draft`, so an interrupted session can be resumed.
    pub fn with_draft(mut self, draft: Option<SessionDraft>) -> Self {
        self.draft = draft;
        self
    }

    pub fn build(mut self) -> Result<WebSessionConfig> {
        let data = self
            .defaults
            .take()
            .unwrap_or_else(|| Value::Object(Map::new()));
        let schema = schema_with_defaults(&self.schema, &data);
        let (schema_title, description) = root_schema_header(&schema);
        let bundle = if let Some(bundle) = self.ui_artifact_bundle.take() {
            bundle.ui
        } else if let Some(bundle) = self.ui_bundle.take() {
            bundle
        } else {
            build_ui_ast_bundle(&schema)?
        };
        self.title = self.title.or(schema_title);
        self.description = self.description.or(description);
        self.schema = schema;
        self.finish(data, bundle)
    }

    pub(crate) fn from_frontend(
        ctx: crate::core::frontend::FrontendContext,
        serve: &ServeOptions,
        images: ImageOptions,
    ) -> Result<WebSessionConfig> {
        let mut builder = Self::new(ctx.schema)
            .with_images(images)
            .with_asset_provider(serve.assets.clone())
            .with_deadline(ctx.deadline)
            .with_draft(ctx.draft)
            .with_theme(serve.theme.clone());
        builder.title = ctx.title;
        builder.description = ctx.description;
        builder.finish(
            ctx.initial_data,
            UiAstBundle {
                ui_ast: ctx.ui_ast,
                layout: ctx.layout,
            },
        )
    }

    fn finish(self, data: Value, bundle: UiAstBundle) -> Result<WebSessionConfig> {
        let (mut ui_ast, layout) = bundle.into_parts();
        let mut resolved = SessionAssets::for_web(&mut ui_ast, &self.images);
        super::image_routes::scope_urls(&mut resolved)?;
        Ok(WebSessionConfig {
            title: self.title,
            description: self.description,
            // Rendered once, here, rather than on every session response: a
            // session is served many times but built once.
            rich: resolved.rich,
            ui_ast,
            layout,
            data,
            schema: self.schema,
            asset_provider: with_session_images(self.asset_provider, resolved.files),
            deadline: self.deadline,
            theme: self.theme,
            draft: self.draft,
        })
    }
}

#[derive(Debug, Clone)]
pub struct WebSessionConfig {
    pub title: Option<String>,
    pub description: Option<String>,
    pub ui_ast: UiAst,
    pub layout: UiLayout,
    /// Rendered rich content for everything the schema declared, computed at
    /// build time and served verbatim afterwards.
    pub rich: Option<RichAssets>,
    pub data: Value,
    pub schema: Value,
    pub asset_provider: Arc<dyn WebAssetProvider>,
    pub deadline: Option<Instant>,
    pub theme: Option<Theme>,
    pub draft: Option<SessionDraft>,
}

impl WebSessionConfig {
    pub fn session_response(&self) -> SessionResponse {
        SessionResponse {
            api_version: API_VERSION.to_string(),
            capabilities: capabilities(self.theme.as_ref(), self.draft.as_ref()),
            title: self.title.clone(),
            description: self.description.clone(),
            ui_ast: self.ui_ast.clone(),
            data: self.data.clone(),
            formats: DocumentFormat::available_formats()
                .into_iter()
                .map(|format| format.to_string())
                .collect(),
            layout: self.layout.clone(),
            rich: self.rich.clone(),
            unembedded_images: Vec::new(),
            expires_in_ms: remaining_ms(self.deadline),
            draft_restored: self.draft.as_ref().is_some_and(|draft| draft.restored),
        }
    }
}

/// How the temporary HTTP server is configured: where it listens, what it
/// serves, and what it serves it wearing.
///
/// Everything web-specific lives here rather than on the shared frontend
/// context, so a TUI-only build never has to know these concepts exist.
#[derive(Debug, Clone)]
pub struct ServeOptions {
    pub host: IpAddr,
    pub port: u16,
    /// What answers the paths the API does not claim. Defaults to the SPA
    /// embedded in the binary; point it at a directory to run a different
    /// frontend entirely.
    pub assets: Arc<dyn WebAssetProvider>,
    /// A user stylesheet, served at `/api/v1/theme.css`.
    pub theme: Option<Theme>,
}

impl ServeOptions {
    /// Listen on `host:port`, serving the embedded SPA with no user theme.
    pub fn new(host: IpAddr, port: u16) -> Self {
        Self {
            host,
            port,
            ..Self::default()
        }
    }

    /// Serve a frontend from `root` instead of the embedded SPA.
    pub fn with_frontend_dir(mut self, root: impl Into<PathBuf>) -> Self {
        self.assets = Arc::new(FilesystemAssets::new(root));
        self
    }

    pub fn with_theme(mut self, theme: Option<Theme>) -> Self {
        self.theme = theme;
        self
    }

    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

impl Default for ServeOptions {
    fn default() -> Self {
        Self {
            host: IpAddr::from([127, 0, 0, 1]),
            port: 0,
            #[allow(clippy::default_constructed_unit_structs)]
            assets: Arc::new(EmbeddedAssets::default()),
            theme: None,
        }
    }
}
