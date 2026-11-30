use std::{future::IntoFuture, net::SocketAddr, sync::Arc, time::Instant};

use anyhow::{Context, Result, anyhow};
use axum::{
    Json, Router,
    body::Body,
    extract::{OriginalUri, Path, State},
    http::{Response, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use jsonschema::{Validator, validator_for};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::{
    net::TcpListener,
    sync::{Mutex, oneshot},
};
#[cfg(feature = "web-types")]
use ts_rs::TS;

use crate::draft::SessionDraft;
use crate::io::{DocumentFormat, output::OutputOptions};
use crate::rich::{RichAssets, images::inline_assets};

use super::assets::WebAssetProvider;
use super::theme::Theme;
use submission::{SessionData, post_exit, post_save};

mod submission;
use crate::core::frontend::SessionOutcome;
use crate::ui_ast::{UiAst, UiLayout};

/// The contract this server speaks, reported in every session response.
///
/// Paths are versioned too (`/api/v1/...`), which is what lets a client fail
/// fast on an incompatible server; this field distinguishes additive revisions
/// within that major version.
pub const API_VERSION: &str = "1.0";

/// An optional part of the contract this session actually offers.
///
/// Check the capabilities in the session before using an optional endpoint.
///
/// - `theme` serves the session stylesheet at `GET /api/v1/theme.css`.
/// - `draft` lets `POST /api/v1/save` save a draft that outlives the process.
/// - `content_render` serves live Mermaid previews at `POST /api/v1/render`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub enum Capability {
    /// `GET /api/v1/theme.css` is served, and the frontend should link it.
    Theme,
    /// Saving writes a draft that outlives the process.
    Draft,
    /// `POST /api/v1/render` is served: this build can render a diagram on
    /// demand, so a live preview is worth mounting at all.
    ContentRender,
}

mod config;
pub use config::{ServeOptions, WebSessionBuilder, WebSessionConfig};

/// What this session offers beyond the mandatory endpoints.
fn capabilities(theme: Option<&Theme>, draft: Option<&SessionDraft>) -> Vec<Capability> {
    let mut capabilities = Vec::new();
    if theme.is_some() {
        capabilities.push(Capability::Theme);
    }
    if draft.is_some() {
        capabilities.push(Capability::Draft);
    }
    // Advertised under exactly the condition that registers the route, so a
    // client told "content render" never finds a 404.
    if cfg!(feature = "mermaid") {
        capabilities.push(Capability::ContentRender);
    }
    capabilities
}

/// Milliseconds left before `deadline`, or `None` when the session is unbounded.
fn remaining_ms(deadline: Option<Instant>) -> Option<u64> {
    deadline.map(|deadline| {
        deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(u64::MAX as u128) as u64
    })
}

pub struct BoundSession {
    router: Router,
    handles: SessionHandles,
    listener: TcpListener,
    addr: SocketAddr,
}

impl BoundSession {
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub async fn run(self) -> Result<SessionOutcome> {
        let Self {
            router,
            handles,
            listener,
            addr: _,
        } = self;
        let (result_rx, shutdown_rx) = handles.into_parts();

        let server = axum::serve(listener, router.into_make_service())
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .into_future();
        let server = tokio::spawn(server);

        let outcome = match result_rx.await {
            Ok(outcome) => outcome,
            Err(_) => match server.await {
                Ok(Ok(())) => {
                    return Err(anyhow!("web session closed before emitting a value"));
                }
                Ok(Err(err)) => {
                    return Err(err).context("web server exited before the session finished");
                }
                Err(err) => {
                    return Err(anyhow!(err))
                        .context("web server task panicked before the session finished");
                }
            },
        };

        match server.await {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                return Err(err).context("web server exited before the session finished");
            }
            Err(err) => {
                return Err(anyhow!(err)).context("web server task panicked");
            }
        }
        Ok(outcome)
    }
}

/// Wire up a session and bind it to `addr`.
///
/// Takes an address rather than the whole [`ServeOptions`]: everything else in
/// that struct describes what to *serve*, and by this point it has already been
/// resolved into `config`. Passing both would invite the two to disagree.
pub async fn bind_session(config: WebSessionConfig, addr: SocketAddr) -> Result<BoundSession> {
    // Captured here rather than inside the blocking task so the timer lands on
    // the caller's runtime, which is the one that will drive the server.
    let runtime = tokio::runtime::Handle::current();
    let wiring = tokio::task::spawn_blocking(move || build_session_wiring(config))
        .await
        .context("failed to build web session state")??;
    wiring.arm_deadline(runtime);
    let listener = TcpListener::bind(addr)
        .await
        .context("failed to bind web listener")?;
    let addr = listener
        .local_addr()
        .context("failed to read bound address")?;
    Ok(BoundSession {
        router: wiring.router,
        handles: wiring.handles,
        listener,
        addr,
    })
}

pub async fn serve_session(config: WebSessionConfig, addr: SocketAddr) -> Result<SessionOutcome> {
    bind_session(config, addr).await?.run().await
}

/// Build the session's routes and shared state.
///
/// Custom HTTP stacks can mount the returned router instead of going through
/// [`bind_session`]. The deadline is armed here, on the calling runtime, so a
/// session wired up this way expires exactly like a bound one: a session that
/// silently never times out would be worse than one with no timeout at all,
/// because the caller would believe the deadline was in force.
///
/// # Panics
///
/// Panics if called outside a Tokio runtime, since there would be nowhere to
/// schedule the deadline on.
pub fn session_router(config: WebSessionConfig) -> Result<(Router, SessionHandles)> {
    let wiring = build_session_wiring(config)?;
    wiring.arm_deadline(tokio::runtime::Handle::current());
    Ok((wiring.router, wiring.handles))
}

/// The pieces a wired-up session is made of, before it is bound to a listener.
struct SessionWiring {
    router: Router,
    handles: SessionHandles,
    state: SharedState,
}

impl SessionWiring {
    /// Schedule the deadline. Does nothing when the session is unbounded.
    fn arm_deadline(&self, runtime: tokio::runtime::Handle) {
        let Some(deadline) = self.state.deadline else {
            return;
        };
        let state = self.state.clone();
        runtime.spawn(async move {
            tokio::time::sleep_until(deadline.into()).await;
            state.data.lock().await.time_out();
        });
    }
}

fn build_session_wiring(config: WebSessionConfig) -> Result<SessionWiring> {
    let WebSessionConfig {
        title,
        description,
        ui_ast,
        layout,
        rich,
        data,
        schema,
        asset_provider,
        deadline,
        theme,
        draft,
    } = config;
    let validator = Arc::new(validator_for(&schema).context("failed to compile JSON schema")?);
    let (result_tx, result_rx) = oneshot::channel();
    let (shutdown_tx, shutdown_rx) = oneshot::channel();
    let shared = SharedState {
        title,
        description,
        ui_ast: Arc::new(ui_ast),
        layout: Arc::new(layout),
        rich,
        data: Arc::new(Mutex::new(SessionData::new(data, result_tx, shutdown_tx))),
        schema: Arc::new(schema),
        formats: DocumentFormat::available_formats(),
        validator,
        asset_provider,
        deadline,
        theme: theme.map(Arc::new),
        draft: draft.map(Arc::new),
    };

    let mut router = Router::new()
        .route("/api/v1/session", get(get_session))
        .route("/api/v1/assets/{id}", get(get_image))
        .route("/api/v1/session/export", get(get_session_export))
        .route("/api/v1/schema", get(get_schema))
        .route("/api/v1/save", post(post_save))
        .route("/api/v1/exit", post(post_exit))
        .route("/api/v1/validate", post(post_validate))
        .route("/api/v1/preview", post(post_preview));

    // Registered only when there is a stylesheet to serve, so the advertised
    // capability and the routing table cannot agree to disagree.
    if shared.theme.is_some() {
        router = router.route("/api/v1/theme.css", get(get_theme_css));
    }
    #[cfg(feature = "mermaid")]
    {
        router = router.route("/api/v1/render", post(post_render));
    }

    let router = router.fallback(static_assets).with_state(shared.clone());

    Ok(SessionWiring {
        router,
        handles: SessionHandles {
            result_rx: Some(result_rx),
            shutdown_rx: Some(shutdown_rx),
        },
        state: shared,
    })
}

pub struct SessionHandles {
    result_rx: Option<oneshot::Receiver<SessionOutcome>>,
    shutdown_rx: Option<oneshot::Receiver<()>>,
}

impl SessionHandles {
    pub fn into_parts(mut self) -> (oneshot::Receiver<SessionOutcome>, oneshot::Receiver<()>) {
        let result = self
            .result_rx
            .take()
            .expect("result receiver already consumed");
        let shutdown = self
            .shutdown_rx
            .take()
            .expect("shutdown receiver already consumed");
        (result, shutdown)
    }
}

#[derive(Clone)]
struct SharedState {
    title: Option<String>,
    description: Option<String>,
    ui_ast: Arc<UiAst>,
    layout: Arc<UiLayout>,
    rich: Option<RichAssets>,
    data: Arc<Mutex<SessionData>>,
    schema: Arc<Value>,
    formats: Vec<DocumentFormat>,
    validator: Arc<Validator>,
    asset_provider: Arc<dyn WebAssetProvider>,
    deadline: Option<Instant>,
    theme: Option<Arc<Theme>>,
    draft: Option<Arc<SessionDraft>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub struct SessionResponse {
    /// The contract revision this payload follows, for example `1.0`. See [`API_VERSION`].
    pub api_version: String,
    /// Optional parts of the contract this session actually offers.
    pub capabilities: Vec<Capability>,
    pub title: Option<String>,
    pub description: Option<String>,
    /// Editable form tree, including schema-authored controls and content.
    pub ui_ast: UiAst,
    /// Initial JSON document displayed in the form.
    pub data: Value,
    pub formats: Vec<String>,
    /// Navigation roots and sections for this form.
    pub layout: UiLayout,
    /// Rendered figures and prose keyed by content id. The map is omitted if the
    /// schema declares no content or the build can render none of its declared
    /// kinds. Clients can display the source of content missing from the map.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "web-types", ts(optional))]
    pub rich: Option<RichAssets>,
    /// Milliseconds until the session is aborted, or `None` when unbounded.
    /// A duration rather than a timestamp so a client on a skewed clock (a
    /// phone on the LAN, say) still counts down correctly. The client displays
    /// the countdown because the server stops answering at expiry.
    #[cfg_attr(feature = "web-types", ts(type = "number | null"))]
    pub expires_in_ms: Option<u64>,
    /// Whether `data` came back from a draft rather than from the caller.
    /// The user typed it once already and is owed the explanation.
    pub draft_restored: bool,
}

async fn get_image(State(state): State<SharedState>, Path(id): Path<String>) -> Response<Body> {
    let id = crate::rich::RichContentId(id);
    if !matches!(
        state.rich.as_ref().and_then(|rich| rich.get(&id)),
        Some(crate::rich::RichAsset::Image {
            data: crate::rich::ImageData::Url(_),
            ..
        })
    ) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(image) = state.asset_provider.declared_image(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    Response::builder()
        .header(header::CONTENT_TYPE, image.mime)
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(Body::from(axum::body::Bytes::from_owner(image.bytes)))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn get_session(State(state): State<SharedState>) -> impl IntoResponse {
    Json(build_session(&state).await)
}

async fn get_session_export(State(state): State<SharedState>) -> impl IntoResponse {
    let mut payload = build_session(&state).await;
    if let Some(rich) = &mut payload.rich {
        inline_assets(rich, |id| state.asset_provider.declared_image(id));
    }
    (
        [(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"session.json\"",
        )],
        Json(payload),
    )
}

async fn build_session(state: &SharedState) -> SessionResponse {
    SessionResponse {
        api_version: API_VERSION.to_string(),
        capabilities: capabilities(state.theme.as_deref(), state.draft.as_deref()),
        title: state.title.clone(),
        description: state.description.clone(),
        ui_ast: (*state.ui_ast).clone(),
        data: state.data.lock().await.current().clone(),
        formats: state.formats.iter().map(|f| f.to_string()).collect(),
        layout: (*state.layout).clone(),
        rich: state.rich.clone(),
        expires_in_ms: remaining_ms(state.deadline),
        draft_restored: state.draft.as_ref().is_some_and(|draft| draft.restored),
    }
}

/// The schema the session was built from, for frontends that would rather
/// render it themselves than consume the UI AST.
async fn get_schema(State(state): State<SharedState>) -> impl IntoResponse {
    Json((*state.schema).clone())
}

async fn get_theme_css(State(state): State<SharedState>) -> Response<Body> {
    let css = state
        .theme
        .as_ref()
        .map(|theme| theme.css().to_string())
        .unwrap_or_default();
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from(css))
        .expect("static header values are valid")
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub(crate) struct ValidateRequest {
    pub data: Value,
}

#[derive(Serialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub(crate) struct ValidationResponse {
    pub ok: bool,
    pub errors: Vec<FieldError>,
}

#[derive(Serialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub(crate) struct FieldError {
    pub pointer: String,
    pub message: String,
}

async fn post_validate(
    State(state): State<SharedState>,
    Json(req): Json<ValidateRequest>,
) -> impl IntoResponse {
    let mut errors = Vec::new();
    for error in state.validator.iter_errors(&req.data) {
        errors.push(FieldError {
            pointer: error.instance_path().to_string(),
            message: error.to_string(),
        });
    }
    Json(ValidationResponse {
        ok: errors.is_empty(),
        errors,
    })
}

#[derive(Deserialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub(crate) struct PreviewRequest {
    pub data: Value,
    pub format: String,
    #[serde(default = "crate::web::session::default_true")]
    #[cfg_attr(feature = "web-types", ts(optional = nullable))]
    pub pretty: bool,
}

#[derive(Serialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export))]
pub(crate) struct PreviewResponse {
    pub payload: String,
}

async fn post_preview(
    State(state): State<SharedState>,
    Json(req): Json<PreviewRequest>,
) -> Result<Json<PreviewResponse>, (StatusCode, Json<Value>)> {
    render_payload(&req.data, &req.format, req.pretty, &state.formats)
        .map(|payload| Json(PreviewResponse { payload }))
        .map_err(|err| (StatusCode::BAD_REQUEST, Json(json!({"error": err}))))
}

fn render_payload(
    data: &Value,
    format_keyword: &str,
    pretty: bool,
    allowed: &[DocumentFormat],
) -> Result<String, String> {
    let format = DocumentFormat::from_keyword(format_keyword)?;
    if !allowed.contains(&format) {
        return Err(format!("format '{format}' is disabled for this build"));
    }
    encode_value(data, format, pretty).map_err(|err| err.to_string())
}

fn encode_value(
    value: &Value,
    format: DocumentFormat,
    pretty: bool,
) -> Result<String, anyhow::Error> {
    OutputOptions::new(format).with_pretty(pretty).render(value)
}

/// The body of `POST /api/v1/render`.
#[cfg(feature = "mermaid")]
#[derive(Deserialize)]
#[cfg_attr(feature = "web-types", derive(TS), ts(export))]
pub(crate) struct RenderRequest {
    /// Only `mermaid` is renderable on demand: raw SVG and markdown are
    /// session-authored content, never user-typed values.
    #[cfg_attr(feature = "web-types", ts(type = "\"mermaid\""))]
    pub kind: String,
    pub source: String,
    #[cfg_attr(feature = "web-types", ts(type = "\"light\" | \"dark\""))]
    pub theme: String,
}

/// Render a diagram the user is editing, as SVG in the requested theme.
///
/// A malformed request (unknown kind or theme) is a 400; a source that will
/// not render is a 422 with the renderer's message — an author error shown
/// next to the source, never a 200 wearing an error costume.
#[cfg(feature = "mermaid")]
async fn post_render(Json(req): Json<RenderRequest>) -> Response<Body> {
    let theme = match req.theme.as_str() {
        "light" => crate::rich::DiagramTheme::Light,
        "dark" => crate::rich::DiagramTheme::Dark,
        other => {
            return render_rejection(
                StatusCode::BAD_REQUEST,
                format!("unknown theme `{other}`; expected `light` or `dark`"),
            );
        }
    };
    if req.kind != "mermaid" {
        return render_rejection(
            StatusCode::BAD_REQUEST,
            format!("unsupported kind `{}`; expected `mermaid`", req.kind),
        );
    }
    match crate::rich::render_diagram(&req.source, theme) {
        Ok(svg) => (StatusCode::OK, Json(json!({ "svg": svg }))).into_response(),
        Err(message) => render_rejection(StatusCode::UNPROCESSABLE_ENTITY, message),
    }
}

#[cfg(feature = "mermaid")]
fn render_rejection(status: StatusCode, message: String) -> Response<Body> {
    (status, Json(json!({ "error": { "message": message } }))).into_response()
}

async fn static_assets(State(state): State<SharedState>, uri: OriginalUri) -> impl IntoResponse {
    if let Some(asset) = state.asset_provider.load(uri.path()) {
        let body = Body::from(asset.contents.into_owned());
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CACHE_CONTROL, "no-store")
            .header(header::CONTENT_TYPE, asset.mime)
            .body(body)
            .unwrap_or_else(|_| {
                Response::builder()
                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                    .body(Body::empty())
                    .unwrap()
            })
    } else {
        Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("not found"))
            .unwrap()
    }
}
