use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};

pub(super) fn workspace_root(start: &Path, user_home: Option<&Path>) -> Result<PathBuf> {
    let mut start = start
        .canonicalize()
        .context("cannot resolve the current directory")?;
    let home = user_home.map(|home| home.canonicalize().unwrap_or_else(|_| home.to_owned()));
    // A worktree can redirect into another workspace that is itself a worktree.
    for _ in 0..8 {
        let mut outermost = None;
        for dir in start.ancestors() {
            if dir.parent().is_none() || Some(dir) == home.as_deref() {
                break;
            }
            match fs::metadata(dir.join(".git")) {
                Ok(meta) if meta.is_dir() || meta.is_file() => outermost = Some((dir, meta)),
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).with_context(|| format!("cannot inspect .git in {dir:?}"));
                }
            }
        }
        let Some((root, marker)) = outermost else {
            return Ok(start);
        };
        if marker.is_file()
            && let Some(main) = linked_main(root)?
        {
            start = main;
        } else {
            return Ok(root.to_owned());
        }
    }
    bail!("too many linked worktree redirects")
}

fn linked_main(root: &Path) -> Result<Option<PathBuf>> {
    let Some(git_dir) = read_git_path(&root.join(".git"), b"gitdir: ")? else {
        return Ok(None);
    };
    let git_dir = root.join(git_dir);
    let common = match read_git_path(&git_dir.join("commondir"), b"") {
        Ok(Some(dir)) => git_dir
            .join(dir)
            .canonicalize()
            .context("cannot resolve Git commondir")?,
        Ok(None) => bail!("empty Git commondir in {git_dir:?}"),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("cannot read commondir in {git_dir:?}"));
        }
    };
    if common.file_name() == Some(OsStr::new(".git")) {
        Ok(common.parent().map(Path::to_owned))
    } else {
        Ok(Some(common))
    }
}

/// Both Git pointers contain a path followed by an optional line ending.
fn read_git_path(file: &Path, prefix: &[u8]) -> io::Result<Option<PathBuf>> {
    let bytes = fs::read(file)?;
    let Some(path) = bytes.strip_prefix(prefix) else {
        return Ok(None);
    };
    let path = path.strip_suffix(b"\n").unwrap_or(path);
    let path = path.strip_suffix(b"\r").unwrap_or(path);
    if path.is_empty() {
        return Ok(None);
    }
    #[cfg(unix)]
    let path = <OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(path);
    #[cfg(not(unix))]
    let path = std::str::from_utf8(path).map_err(io::Error::other)?;
    Ok(Some(PathBuf::from(path)))
}
