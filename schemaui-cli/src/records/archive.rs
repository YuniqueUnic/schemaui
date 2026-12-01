use std::{
    fs,
    io::{self, Write},
};

use anyhow::{Context, Result};
use schemaui::{DocumentFormat, OutputOptions};
use serde_json::Value;

use super::{RecordEntry, path_line};

#[derive(Debug)]
pub(crate) struct RecordArchive {
    entries: Vec<RecordEntry>,
    schema: String,
    force: bool,
}

impl RecordArchive {
    pub(crate) fn prepare(
        entries: Vec<RecordEntry>,
        schema: &Value,
        format: DocumentFormat,
        force: bool,
    ) -> Result<Option<Self>> {
        if entries.is_empty() {
            return Ok(None);
        }
        let mut schema = OutputOptions::new(format).render(schema)?;
        schema.push('\n');
        let mut stderr = io::stderr().lock();
        for entry in &entries {
            path_line(&mut stderr, b"schemaui: record schema ", &entry.schema)?;
            path_line(&mut stderr, b"schemaui: record answer ", &entry.answer)?;
        }
        Ok(Some(Self {
            entries,
            schema,
            force,
        }))
    }

    pub(crate) fn with_schemas(self, write_outputs: impl FnOnce() -> Result<()>) -> Result<()> {
        let mut written = Vec::new();
        let result = (|| {
            for entry in &self.entries {
                for path in [&entry.schema, &entry.answer] {
                    let dir = path.parent().expect("record path has a parent directory");
                    fs::create_dir_all(dir)
                        .with_context(|| format!("cannot create {}", dir.display()))?;
                }
                let mut file = if self.force {
                    fs::File::create(&entry.schema)
                } else {
                    fs::File::create_new(&entry.schema)
                }
                .with_context(|| {
                    format!("cannot create record schema {}", entry.schema.display())
                })?;
                written.push(&entry.schema);
                file.write_all(self.schema.as_bytes()).with_context(|| {
                    format!("cannot write record schema {}", entry.schema.display())
                })?;
            }
            write_outputs()
        })();
        if result.is_err() {
            for path in written {
                let _ = fs::remove_file(path);
            }
        }
        result
    }
}
