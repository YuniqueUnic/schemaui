use std::fs;

use anyhow::{Context, Result};
use schemaui::precompile::tui as pre_tui;
use schemaui::{FrontendOptions, UiOptions};

use crate::cli::{CommonArgs, TuiSnapshotCommand};
use crate::session::diagnostics::DiagnosticCollector;
use crate::session::inputs::load_inputs;
use crate::session::lifecycle;
use crate::session::prepare_session;
use crate::session::schema_source::resolve_session_inputs;

pub fn run_cli(args: &CommonArgs) -> Result<()> {
    // Explicitly refused rather than quietly dropped: a user who asked for a
    // theme and got the default one deserves to know the flag did nothing,
    // rather than concluding their stylesheet is broken.
    if let Some(path) = args.web_theme.as_ref() {
        eprintln!(
            "schemaui: --web-theme {} has no effect in TUI mode; terminals do not render CSS",
            path.display()
        );
    }
    let mut options = UiOptions::default();
    if let Some(path) = args.keymap.as_ref() {
        let raw =
            fs::read_to_string(path).with_context(|| format!("read keymap {}", path.display()))?;
        options = options.with_keymap_json(&raw)?;
        options.validate_commands()?;
    }
    if let Some(protocol) = args.image_protocol {
        options = options.with_image_protocol(protocol);
    }
    if let Some(cell_size) = args.image_cell_size {
        options = options.with_image_cell_size(cell_size);
    }
    lifecycle::run(prepare_session(args)?, args.timeout, |ui, images| {
        options.images = images;
        ui.run(FrontendOptions::Tui(options))
    })
}

pub fn run_snapshot_cli(cmd: TuiSnapshotCommand) -> Result<()> {
    let mut diagnostics = DiagnosticCollector::default();
    let (schema, config) = load_inputs(&cmd.common, &mut diagnostics);
    diagnostics.into_result()?;
    let resolved = resolve_session_inputs(schema.document, config.document)?;

    fs::create_dir_all(&cmd.out_dir)?;
    let tui_module = cmd.out_dir.join("tui_artifacts.rs");
    let form_module = cmd.out_dir.join("tui_form_schema.rs");
    let layout_module = cmd.out_dir.join("tui_layout_nav.rs");

    let bundle = schemaui::precompile::build_ui_artifact_bundle_with_images(
        &resolved.schema,
        resolved.defaults.as_ref(),
        &cmd.common.image_options(resolved.schema_directory),
    )?;
    crate::session::diagnostics::report_unembedded_images(&bundle.unembedded_images);
    pre_tui::write_tui_artifacts_module(&bundle.tui, &tui_module, &cmd.tui_fn)?;
    pre_tui::write_tui_form_schema_module(&bundle.tui.form_schema, &form_module, &cmd.form_fn)?;
    pre_tui::write_tui_layout_nav_module(&bundle.tui.layout_nav, &layout_module, &cmd.layout_fn)?;

    eprintln!("Generated TUI artifact modules:");
    eprintln!("  TuiArtifacts module:    {:?}", tui_module);
    eprintln!("  FormSchema module:      {:?}", form_module);
    eprintln!("  LayoutNavModel module:  {:?}", layout_module);

    Ok(())
}
