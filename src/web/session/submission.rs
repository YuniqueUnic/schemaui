use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::oneshot;
#[cfg(feature = "web-types")]
use ts_rs::TS;

use super::SharedState;
use crate::SessionOutcome;

/// The displayed value starts with the form's defaults or restored draft.
/// Exit without saving submits only an explicit save.
pub(super) struct SessionData {
    initial: Value,
    last_saved: Option<Value>,
    finish: Option<FinishLine>,
}

struct FinishLine {
    result: oneshot::Sender<SessionOutcome>,
    shutdown: oneshot::Sender<()>,
}

impl FinishLine {
    fn complete(self, outcome: SessionOutcome) {
        let _ = self.result.send(outcome);
        let _ = self.shutdown.send(());
    }
}

impl SessionData {
    pub(super) fn new(
        initial: Value,
        result: oneshot::Sender<SessionOutcome>,
        shutdown: oneshot::Sender<()>,
    ) -> Self {
        Self {
            initial,
            last_saved: None,
            finish: Some(FinishLine { result, shutdown }),
        }
    }

    pub(super) fn current(&self) -> &Value {
        self.last_saved.as_ref().unwrap_or(&self.initial)
    }

    pub(super) fn time_out(&mut self) {
        if let Some(finish) = self.finish.take() {
            finish.complete(SessionOutcome::TimedOut);
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export, export_to = "web/types/"))]
pub(super) struct SaveRequest {
    #[cfg_attr(feature = "web-types", ts(type = "Record<string, unknown>"))]
    pub data: Value,
}

/// Checkpoint an explicit save and use it for subsequent session reads.
pub(super) async fn post_save(
    State(state): State<SharedState>,
    Json(req): Json<SaveRequest>,
) -> (StatusCode, Json<Value>) {
    let mut data = state.data.lock().await;
    if data.finish.is_none() {
        return (
            StatusCode::GONE,
            Json(json!({"error": "session already closed"})),
        );
    }
    if let Some(draft) = state.draft.as_ref()
        && let Err(err) = draft.store.save(&req.data)
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": format!("failed to write draft: {err:#}")})),
        );
    }
    data.last_saved = Some(req.data);
    (StatusCode::OK, Json(json!({"status": "saved"})))
}

#[derive(Deserialize)]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export, export_to = "web/types/"))]
pub(super) struct ExitRequest {
    #[cfg_attr(feature = "web-types", ts(type = "Record<string, unknown>"))]
    pub data: Value,
    #[serde(default = "super::default_true")]
    pub commit: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export, export_to = "web/types/"))]
pub(super) enum ExitOutcome {
    Completed,
    Cancelled,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
#[cfg_attr(feature = "web-types", derive(TS))]
#[cfg_attr(feature = "web-types", ts(export, export_to = "web/types/"))]
pub(super) enum ExitResponse {
    Closing { outcome: ExitOutcome },
}

/// Return `status: "closing"` and `outcome: "completed"` when submitting a value,
/// or `outcome: "cancelled"` when leaving without one. A true `commit` submits the
/// request data. A false `commit` ignores it and uses the last explicit save.
pub(super) async fn post_exit(
    State(state): State<SharedState>,
    Json(req): Json<ExitRequest>,
) -> Result<Json<ExitResponse>, (StatusCode, Json<Value>)> {
    let mut data = state.data.lock().await;
    let Some(finish) = data.finish.take() else {
        return Err((
            StatusCode::GONE,
            Json(json!({"error": "session already closed"})),
        ));
    };
    let submitted = if req.commit {
        Some(req.data)
    } else {
        data.last_saved.clone()
    };
    let outcome = if let Some(value) = submitted {
        if let Some(draft) = state.draft.as_ref() {
            draft.store.discard();
        }
        finish.complete(SessionOutcome::Completed(value));
        ExitOutcome::Completed
    } else {
        finish.complete(SessionOutcome::Cancelled);
        ExitOutcome::Cancelled
    };
    Ok(Json(ExitResponse::Closing { outcome }))
}
