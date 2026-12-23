//! Crash-durable atomic file replacement.

use anyhow::{Context, Result};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Atomically replace `path` with `contents`, durably.
///
/// Writes the contents to a temporary file in the destination directory,
/// `fsync`s it, renames it over `path`, and then `fsync`s the directory entry.
/// A crash or power loss therefore leaves either the previous file or the
/// complete new file at `path`, never a truncated one.
///
/// The temporary file is created owner-only (`0600` on Unix), matching the
/// daemon state files that contain PIDs and rootfs paths.
///
/// # Errors
///
/// Returns an error when the temporary file cannot be created or written, when
/// the rename fails, or when a required `fsync` fails.
pub fn write_atomic(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map_or_else(|| Path::new("."), |parent| parent);

    let temporary = temporary_path(parent);
    let result = write_and_replace(&temporary, path, parent, contents);
    if result.is_err() {
        // Best effort: the write already failed, so a stale temporary file is
        // only litter. If removal fails there is nothing further to do.
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

/// A unique sibling of `path` so the final rename stays on one filesystem.
fn temporary_path(parent: &Path) -> PathBuf {
    parent.join(format!(
        ".minibox-atomic-{}-{}.tmp",
        std::process::id(),
        uuid::Uuid::new_v4()
    ))
}

fn write_and_replace(temporary: &Path, path: &Path, parent: &Path, contents: &[u8]) -> Result<()> {
    let mut file = create_private_file(temporary)
        .with_context(|| format!("create temporary file in {}", parent.display()))?;
    file.write_all(contents)
        .with_context(|| format!("write temporary file for {}", path.display()))?;
    file.sync_all()
        .with_context(|| format!("fsync temporary file for {}", path.display()))?;
    drop(file);
    std::fs::rename(temporary, path).with_context(|| format!("persist {}", path.display()))?;
    sync_directory(parent)
}

#[cfg(unix)]
fn create_private_file(path: &Path) -> std::io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;

    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn create_private_file(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

/// `fsync` a directory so a rename inside it survives a crash.
///
/// macOS rejects `fsync` on a directory with `EINVAL`; there the rename is as
/// durable as the filesystem offers and the error is not actionable.
fn sync_directory(parent: &Path) -> Result<()> {
    let directory = std::fs::File::open(parent)
        .with_context(|| format!("open directory {} for fsync", parent.display()))?;
    match directory.sync_all() {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => Ok(()),
        Err(error) => Err(error).with_context(|| format!("fsync directory {}", parent.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_new_file() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("state.json");

        write_atomic(&path, b"first").expect("write");

        assert_eq!(std::fs::read(&path).expect("read"), b"first");
    }

    #[test]
    fn replaces_an_existing_file() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("state.json");
        std::fs::write(&path, b"old").expect("seed");

        write_atomic(&path, b"new").expect("write");

        assert_eq!(std::fs::read(&path).expect("read"), b"new");
    }

    #[test]
    fn leaves_no_temporary_files_behind() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("state.json");

        write_atomic(&path, b"data").expect("write");

        let entries: Vec<std::ffi::OsString> = std::fs::read_dir(dir.path())
            .expect("read_dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(entries, vec![std::ffi::OsString::from("state.json")]);
    }

    #[cfg(unix)]
    #[test]
    fn result_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("state.json");

        write_atomic(&path, b"secret").expect("write");

        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "state files must stay owner-only");
    }
}
