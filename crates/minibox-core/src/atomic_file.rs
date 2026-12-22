//! Crash-durable atomic file replacement.

use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;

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

    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("create temporary file in {}", parent.display()))?;
    temporary
        .write_all(contents)
        .with_context(|| format!("write temporary file for {}", path.display()))?;
    temporary
        .as_file()
        .sync_all()
        .with_context(|| format!("fsync temporary file for {}", path.display()))?;
    temporary
        .persist(path)
        .map_err(|error| error.error)
        .with_context(|| format!("persist {}", path.display()))?;
    sync_directory(parent)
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
