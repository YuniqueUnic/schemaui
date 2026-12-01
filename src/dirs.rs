//! Per-user directories used by schemaui.

use std::{
    env,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy)]
pub(crate) enum Layout {
    Windows,
    MacOs,
    Xdg,
}

impl Layout {
    fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Xdg
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum UserDir {
    State,
    Data,
}

impl UserDir {
    pub(crate) fn resolve_in(
        self,
        layout: Layout,
        home: Option<&Path>,
        xdg_home: Option<&Path>,
        local_app_data: Option<&Path>,
    ) -> Option<PathBuf> {
        let base = match layout {
            Layout::Windows => local_app_data?.to_owned(),
            Layout::MacOs => home?.join("Library").join("Application Support"),
            Layout::Xdg => match xdg_home {
                Some(dir) => dir.to_owned(),
                None => home?.join(".local").join(match self {
                    Self::State => "state",
                    Self::Data => "share",
                }),
            },
        };
        Some(base.join("schemaui"))
    }

    fn resolve(self) -> Option<PathBuf> {
        // Preserve existing draft lookups for explicitly empty state directory settings.
        let path_var = |name| {
            env::var_os(name)
                .filter(|v| matches!(self, Self::State) || !v.is_empty())
                .map(PathBuf::from)
        };
        let xdg_var = match self {
            Self::State => "XDG_STATE_HOME",
            Self::Data => "XDG_DATA_HOME",
        };
        self.resolve_in(
            Layout::current(),
            path_var("HOME").as_deref(),
            path_var(xdg_var).as_deref(),
            path_var("LOCALAPPDATA").as_deref(),
        )
    }
}

/// Where schemaui keeps per-user state, including session drafts.
pub fn state_dir() -> Option<PathBuf> {
    UserDir::State.resolve()
}

/// Where schemaui keeps per-user data, including records.
pub fn data_dir() -> Option<PathBuf> {
    UserDir::Data.resolve()
}
