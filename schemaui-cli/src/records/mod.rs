//! The CLI's record: endpoint, shared by schema, config and output specs.

#[cfg(any(feature = "web", feature = "tui"))]
mod archive;
mod workspace;

use std::{
    env,
    ffi::OsStr,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

use anyhow::{Context, Result, ensure};
use schemaui::DocumentFormat;
use time::{OffsetDateTime, PlainDateTime, UtcOffset, format_description};

#[cfg(any(feature = "web", feature = "tui"))]
pub(crate) use archive::RecordArchive;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RecordEntry {
    pub(crate) schema: PathBuf,
    pub(crate) answer: PathBuf,
}

const EXTENSIONS: [&str; 4] = ["json", "yaml", "yml", "toml"];

static STAMP_FORMAT: LazyLock<Vec<format_description::BorrowedFormatItem<'static>>> =
    LazyLock::new(|| {
        format_description::parse_borrowed::<2>("[year][month][day]-[hour][minute][second]")
            .expect("valid record timestamp format")
    });

pub(crate) fn timestamp() -> Result<String> {
    let now = OffsetDateTime::now_utc();
    // Some systems cannot determine a local offset. Use the same instant in UTC.
    let offset = UtcOffset::local_offset_at(now).unwrap_or(UtcOffset::UTC);
    Ok(now.to_offset(offset).format(&*STAMP_FORMAT)?)
}

#[derive(Clone, Copy)]
pub(crate) enum Role {
    Schema,
    Answer,
}

impl Role {
    pub(crate) fn input_label(self) -> &'static str {
        match self {
            Self::Schema => "schema",
            Self::Answer => "config",
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::Schema => "schemas",
            Self::Answer => "answers",
        }
    }
}

pub(crate) struct RecordSpec<'a> {
    workspace: Option<&'a str>,
    topic: &'a str,
}

impl<'a> RecordSpec<'a> {
    pub(crate) fn parse(raw: &'a str) -> Result<Option<Self>> {
        let Some(name) = raw.strip_prefix("record:") else {
            return Ok(None);
        };
        let (workspace, topic) = match name.split_once('/') {
            Some((workspace, topic)) => (Some(workspace), topic),
            None => (None, name),
        };
        for segment in workspace.into_iter().chain([topic]) {
            ensure!(
                safe_segment(segment),
                "invalid record name {name:?}: expected record:<topic> or record:<workspace>/<topic>, with one directory name per segment"
            );
        }
        Ok(Some(Self { workspace, topic }))
    }

    pub(crate) fn newest(&self, role: Role) -> Result<PathBuf> {
        let dir = record_dir(self.workspace)?.join(role.folder());
        let prefix = format!("{}-", self.topic);
        let mut newest = None;
        match fs::read_dir(&dir) {
            Ok(entries) => {
                for entry in entries {
                    let path = entry?.path();
                    let Some((stem, ext)) = path
                        .file_name()
                        .and_then(OsStr::to_str)
                        .and_then(|s| s.rsplit_once('.'))
                    else {
                        continue;
                    };
                    if !EXTENSIONS.contains(&ext) {
                        continue;
                    }
                    let Some(stamp) = stem.strip_prefix(&prefix) else {
                        continue;
                    };
                    if stamp.len() == 15
                        && PlainDateTime::parse(stamp, &*STAMP_FORMAT).is_ok()
                        && path.is_file()
                        && newest.as_ref().is_none_or(|last| path > *last)
                    {
                        newest = Some(path);
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("cannot read records in {dir:?}")),
        }
        newest.with_context(|| format!("no record for topic {:?} in {}", self.topic, dir.display()))
    }

    pub(crate) fn entry(
        &self,
        stamp: &str,
        schema: DocumentFormat,
        answer: DocumentFormat,
    ) -> Result<RecordEntry> {
        let dir = record_dir(self.workspace)?;
        let stem = format!("{}-{stamp}", self.topic);
        Ok(RecordEntry {
            schema: dir
                .join(Role::Schema.folder())
                .join(format!("{stem}.{schema}")),
            answer: dir
                .join(Role::Answer.folder())
                .join(format!("{stem}.{answer}")),
        })
    }
}

fn safe_segment(name: &str) -> bool {
    matches!(
        Path::new(name).components().next(),
        Some(Component::Normal(_))
    ) && name.trim() == name
        && !name.contains(['/', '\\', '\0', '\r', '\n'])
}

fn record_dir(workspace: Option<&str>) -> Result<PathBuf> {
    let base = env::var_os("SCHEMAUI_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| schemaui::dirs::data_dir().map(|dir| dir.join("records")))
        .context("no directory for records; set SCHEMAUI_HOME")?;
    let base = std::path::absolute(base)?;
    let dir = match workspace {
        Some(name) => base.join(name),
        None => {
            let user_home = env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            let root = workspace::workspace_root(&env::current_dir()?, user_home.as_deref())?;
            base.join(root.file_name().unwrap_or(OsStr::new("root")))
        }
    };
    ensure!(
        !dir.as_os_str()
            .as_encoded_bytes()
            .iter()
            .any(|b| matches!(b, b'\r' | b'\n')),
        "the record directory contains a line break"
    );
    Ok(dir)
}

fn path_line(out: &mut impl Write, prefix: &[u8], path: &Path) -> io::Result<()> {
    out.write_all(prefix)?;
    out.write_all(path.as_os_str().as_encoded_bytes())?;
    out.write_all(b"\n")
}

/// Print the directory for the current workspace without creating it.
pub fn print_record_dir() -> Result<()> {
    Ok(path_line(
        &mut io::stdout().lock(),
        b"",
        &record_dir(None)?,
    )?)
}
