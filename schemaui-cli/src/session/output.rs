use std::path::PathBuf;

use schemaui::{DocumentFormat, OutputDestination, OutputOptions};

use crate::{
    cli::CommonArgs,
    records::{RecordEntry, RecordSpec, timestamp},
};

use super::diagnostics::DiagnosticCollector;
use super::format::{ExtensionFormat, probe_format_from_extension};

pub fn build_output_options(
    args: &CommonArgs,
    config_hint: Option<DocumentFormat>,
    schema_hint: Option<DocumentFormat>,
    schema_format: DocumentFormat,
    diagnostics: &mut DiagnosticCollector,
) -> (Option<OutputOptions>, Vec<RecordEntry>) {
    let mut destinations = Vec::new();
    let mut record_specs = Vec::new();
    let explicit_outputs = !args.outputs.is_empty();

    for raw in &args.outputs {
        if raw.trim().is_empty() {
            diagnostics.push_output("output destination cannot be empty");
            continue;
        }
        match RecordSpec::parse(raw) {
            Ok(Some(record)) => record_specs.push((destinations.len(), record)),
            Ok(None) if raw == "-" => destinations.push(OutputDestination::Stdout),
            Ok(None) => destinations.push(OutputDestination::file(raw)),
            Err(error) => diagnostics.push_output(error.to_string()),
        }
    }

    if destinations.is_empty() && !explicit_outputs {
        if let Some(path) = args.temp_file.clone() {
            destinations.push(OutputDestination::file(path));
        } else {
            destinations.push(OutputDestination::Stdout);
        }
    }

    if destinations.is_empty() && record_specs.is_empty() {
        return (None, Vec::new());
    }

    let mut file_paths: Vec<PathBuf> = destinations
        .iter()
        .filter_map(|dest| match dest {
            OutputDestination::File(path) => Some(path.clone()),
            OutputDestination::Stdout => None,
        })
        .collect();

    let start = diagnostics.len();
    let format = if file_paths.is_empty() {
        determine_stdout_format(config_hint, schema_hint)
    } else {
        infer_format_from_files(&file_paths, diagnostics)
            .or(config_hint)
            .or(schema_hint)
            .unwrap_or_default()
    };

    let mut records = Vec::new();
    if !record_specs.is_empty() {
        match timestamp() {
            Ok(stamp) => {
                for (preceding_files_and_stdout, spec) in record_specs {
                    match spec.entry(&stamp, schema_format, format) {
                        Ok(entry) if !records.contains(&entry) => {
                            // Expand the record in its original -o position after choosing the format.
                            destinations.insert(
                                preceding_files_and_stdout + records.len(),
                                OutputDestination::file(&entry.answer),
                            );
                            file_paths.extend([entry.schema.clone(), entry.answer.clone()]);
                            records.push(entry);
                        }
                        Ok(_) => {}
                        Err(error) => diagnostics.push_output(error.to_string()),
                    }
                }
            }
            Err(error) => diagnostics.push_output(error.to_string()),
        }
    }
    ensure_output_paths_available(&file_paths, args.force, diagnostics);
    if diagnostics.len() > start {
        return (None, records);
    }

    let options = OutputOptions {
        destinations,
        pretty: !args.no_pretty,
        format,
    };

    (Some(options), records)
}

fn ensure_output_paths_available(
    paths: &[PathBuf],
    force: bool,
    diagnostics: &mut DiagnosticCollector,
) {
    if force {
        return;
    }
    for path in paths {
        if path.exists() {
            diagnostics.push_output(format!(
                "file {} already exists (pass --force to overwrite)",
                path.display()
            ));
        }
    }
}

fn determine_stdout_format(
    config_hint: Option<DocumentFormat>,
    schema_hint: Option<DocumentFormat>,
) -> DocumentFormat {
    config_hint.or(schema_hint).unwrap_or_default()
}

fn infer_format_from_files(
    file_paths: &[PathBuf],
    diagnostics: &mut DiagnosticCollector,
) -> Option<DocumentFormat> {
    let mut detected: Option<DocumentFormat> = None;
    for path in file_paths {
        match probe_format_from_extension(path) {
            ExtensionFormat::Known(format) => {
                if let Some(existing) = detected {
                    if existing != format {
                        diagnostics.push_output(format!(
                            "output file {} uses {format} but other destinations use {existing}; align extensions",
                            path.display()
                        ));
                    }
                } else {
                    detected = Some(format);
                }
            }
            ExtensionFormat::UnsupportedFeature {
                format_name,
                feature_flag,
            } => diagnostics.push_output(format!(
                "output file {} requires {format_name} support, but this build was compiled without the '{feature_flag}' feature",
                path.display()
            )),
            ExtensionFormat::Unknown => diagnostics.push_output(format!(
                "cannot infer format from output file {}; use .json/.yaml/.toml",
                path.display()
            )),
        }
    }
    detected
}
