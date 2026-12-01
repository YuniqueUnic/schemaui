use std::path::Path;

use schemaui::DocumentFormat;

use crate::{
    cli::CommonArgs,
    records::{RecordSpec, Role},
};

use super::{
    diagnostics::DiagnosticCollector,
    format::resolve_format_hint,
    schema_source::{LoadedDocument, load_document, load_record_document},
};

#[derive(Default)]
pub(crate) struct Input {
    pub(crate) document: Option<LoadedDocument>,
    pub(crate) format_hint: Option<DocumentFormat>,
}

pub(crate) fn load_inputs(
    args: &CommonArgs,
    diagnostics: &mut DiagnosticCollector,
) -> (Input, Input) {
    if args.schema.as_deref() == Some("-") && args.config.as_deref() == Some("-") {
        diagnostics.push_input("schema/config", "cannot read schema and config from stdin simultaneously; provide inline content or files");
        return Default::default();
    }
    let mut read = |spec: Option<&str>, role: Role| {
        let Some(spec) = spec else {
            return Input::default();
        };
        let label = role.input_label();
        let record = match RecordSpec::parse(spec)
            .and_then(|endpoint| endpoint.map(|r| r.newest(role)).transpose())
        {
            Ok(path) => path,
            Err(error) => {
                diagnostics.push_input(label, error.to_string());
                return Input::default();
            }
        };
        let hint = resolve_format_hint(
            record.as_deref().unwrap_or_else(|| Path::new(spec)),
            label,
            diagnostics,
        );
        if hint.blocked {
            return Input::default();
        }
        let document = match record {
            Some(path) => load_record_document(path, hint.hint.format, role),
            None => load_document(spec, hint.hint.format, label),
        };
        match document {
            Ok(document) => Input {
                document: Some(document),
                format_hint: hint.hint.extension_value(),
            },
            Err(error) => {
                diagnostics.push_input(label, format!("{error:#}"));
                Input {
                    document: None,
                    format_hint: hint.hint.extension_value(),
                }
            }
        }
    };
    (
        read(args.schema.as_deref(), Role::Schema),
        read(args.config.as_deref(), Role::Answer),
    )
}
