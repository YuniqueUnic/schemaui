use anyhow::{Result, anyhow};
use schemaui::DraftStore;
use serde_json::Value;

use crate::cli::CommonArgs;

use super::bundle::SessionBundle;
use super::diagnostics::DiagnosticCollector;
use super::inputs::load_inputs;
use super::output::build_output_options;
use super::schema_source::resolve_session_inputs;
#[cfg(any(feature = "web", feature = "tui"))]
use crate::records::RecordArchive;

pub fn prepare_session(args: &CommonArgs) -> Result<SessionBundle> {
    let mut diagnostics = DiagnosticCollector::default();

    let (schema, config) = load_inputs(args, &mut diagnostics);
    let resolved = if schema.document.is_some() || config.document.is_some() {
        match resolve_session_inputs(schema.document, config.document) {
            Ok(inputs) => Some(inputs),
            Err(error) => {
                diagnostics.push_input("schema/config", format!("{error:#}"));
                None
            }
        }
    } else {
        None
    };
    let (output_settings, records) = build_output_options(
        args,
        config.format_hint,
        schema.format_hint,
        resolved
            .as_ref()
            .map(|inputs| inputs.schema_format)
            .unwrap_or_default(),
        &mut diagnostics,
    );
    diagnostics.into_result()?;
    let resolved = resolved.ok_or_else(|| anyhow!("provide at least --schema or --config"))?;
    #[cfg(not(any(feature = "web", feature = "tui")))]
    anyhow::ensure!(
        records.is_empty(),
        "record output requires a Web or TUI session"
    );
    #[cfg(any(feature = "web", feature = "tui"))]
    let archive = RecordArchive::prepare(
        records,
        &resolved.schema,
        resolved.schema_format,
        args.force,
    )?;
    let draft = resolve_draft(args, &resolved.schema);

    Ok(SessionBundle {
        images: args.image_options(resolved.schema_directory),
        schema: resolved.schema,
        defaults: resolved.defaults,
        title: args.title.clone(),
        description: args.description.clone(),
        output: output_settings,
        #[cfg(any(feature = "web", feature = "tui"))]
        archive,
        draft,
    })
}

/// Where this run keeps its draft.
///
/// Drafts are on by default: a session that is interrupted after an explicit
/// save is exactly the case they exist for, and asking users to opt in would
/// mean only those who already lost work ever turn them on. A machine with no
/// usable state directory runs without one, with a warning — losing drafts is
/// not a reason to refuse to show a form.
fn resolve_draft(args: &CommonArgs, schema: &Value) -> Option<DraftStore> {
    if let Some(path) = args.draft.as_ref() {
        return Some(DraftStore::at(path));
    }
    match DraftStore::for_schema(schema) {
        Ok(store) => Some(store),
        Err(err) => {
            eprintln!("schemaui: drafts are disabled for this run ({err:#})");
            None
        }
    }
}
