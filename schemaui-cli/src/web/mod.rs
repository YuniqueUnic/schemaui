use std::{fs, path::PathBuf};

use anyhow::Result;
use schemaui::Theme;
use schemaui::precompile::web::{
    build_session_snapshot_with_images, write_session_snapshot_json,
    write_session_snapshot_ts_module,
};
use schemaui::web::session::ServeOptions as WebServeOptions;

use crate::cli::{WebCommand, WebSnapshotCommand};
use crate::session::diagnostics::DiagnosticCollector;
use crate::session::inputs::load_inputs;
use crate::session::lifecycle;
use crate::session::prepare_session;
use crate::session::schema_source::resolve_session_inputs;

pub fn run_cli(cmd: WebCommand) -> Result<()> {
    let session = prepare_session(&cmd.common)?;
    let mut serve =
        WebServeOptions::new(cmd.host, cmd.port).with_theme(load_theme(cmd.common.web_theme));
    if let Some(dir) = cmd.frontend {
        serve = serve.with_frontend_dir(dir);
    }

    lifecycle::run(session, cmd.common.timeout, |ui, images| {
        ui.run_web_with_images(serve, images)
    })
}

/// Read `--web-theme`, or carry on without one.
///
/// A stylesheet that will not load is worth saying out loud but not worth
/// refusing to open the form over: the session is still perfectly usable in the
/// default theme, and aborting would cost the user their actual task.
fn load_theme(path: Option<PathBuf>) -> Option<Theme> {
    let path = path?;
    match Theme::from_path(&path) {
        Ok(theme) => Some(theme),
        Err(err) => {
            eprintln!(
                "schemaui: ignoring --web-theme {} and using the default theme ({err:#})",
                path.display()
            );
            None
        }
    }
}

pub fn run_snapshot_cli(cmd: WebSnapshotCommand) -> Result<()> {
    let mut diagnostics = DiagnosticCollector::default();
    let (schema, config) = load_inputs(&cmd.common, &mut diagnostics);
    diagnostics.into_result()?;
    let resolved = resolve_session_inputs(schema.document, config.document)?;
    let mut snapshot = build_session_snapshot_with_images(
        &resolved.schema,
        resolved.defaults.as_ref(),
        &cmd.common.image_options(resolved.schema_directory),
    )?;
    if let Some(title) = cmd.common.title {
        snapshot.title = Some(title);
    }
    if let Some(description) = cmd.common.description {
        snapshot.description = Some(description);
    }

    fs::create_dir_all(&cmd.out_dir)?;
    let json_out = cmd.out_dir.join("session_snapshot.json");
    let ts_out = cmd.out_dir.join("session_snapshot.ts");

    crate::session::diagnostics::report_unembedded_images(&snapshot.unembedded_images);
    write_session_snapshot_json(&snapshot, &json_out)?;
    write_session_snapshot_ts_module(&snapshot, &ts_out, &cmd.ts_export)?;

    eprintln!("Generated Web precompile snapshots:");
    eprintln!("  JSON:      {:?}", json_out);
    eprintln!("  TypeScript: {:?}", ts_out);

    Ok(())
}
