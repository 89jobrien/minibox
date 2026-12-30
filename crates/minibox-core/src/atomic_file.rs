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
/// The resulting file is always owner-only (`0600` on Unix), regardless of the
/// mode of any file it replaces, matching the daemon state files that contain
/// PIDs and rootfs paths.
///
/// The temporary file lives in the destination's parent directory and is named
/// `.minibox-atomic-{pid}-{uuid}.tmp`. A crash between create and rename leaks
/// that file; nothing sweeps them, so they are harmless but never reclaimed.
///
/// # Errors
///
/// Returns an error when the temporary file cannot be created or written, when
/// the rename fails, or when a required `fsync` fails. The final directory
/// `fsync` runs after the rename, so an error from it means `path` already holds
/// the new contents but the rename may not survive a crash.
pub fn write_atomic(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map_or_else(|| Path::new("."), |parent| parent);

    let temporary = temporary_path(parent);
    let result = write_and_replace(&temporary, path, parent, contents);
    if result.is_err()
        && let Err(error) = std::fs::remove_file(&temporary)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(
            path = %temporary.display(),
            error = %error,
            "atomic_file: temporary file cleanup failed"
        );
    }
    result
}

/// A unique file in `parent` so the final rename stays on one filesystem.
fn temporary_path(parent: &Path) -> PathBuf {
    parent.join(format!(
        ".minibox-atomic-{}-{}.tmp",
        std::process::id(),
        uuid::Uuid::new_v4()
    ))
}

/// The four filesystem steps of a durable replace, in the order they must happen.
///
/// Exists so the ordering in [`write_and_replace`] can be exercised against a
/// simulated filesystem that models un-synced data being lost on a crash.
trait DurableFs {
    /// What `write_temp` hands back so `sync_temp` flushes the very file that
    /// was written, not whatever currently sits at the path.
    type Handle;

    /// Create `path` exclusively (owner-only) and write `contents` to it.
    fn write_temp(&self, path: &Path, contents: &[u8]) -> std::io::Result<Self::Handle>;
    /// Make the contents behind `handle` durable, then release it.
    fn sync_temp(&self, handle: Self::Handle) -> std::io::Result<()>;
    /// Replace `to` with `from`.
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()>;
    /// Make the directory entry changes inside `parent` durable.
    fn sync_dir(&self, parent: &Path) -> std::io::Result<()>;
}

/// The real filesystem.
struct RealFs;

impl DurableFs for RealFs {
    type Handle = File;

    fn write_temp(&self, path: &Path, contents: &[u8]) -> std::io::Result<File> {
        let mut file = create_private_file(path)?;
        file.write_all(contents)?;
        Ok(file)
    }

    fn sync_temp(&self, handle: File) -> std::io::Result<()> {
        handle.sync_all()
    }

    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }

    fn sync_dir(&self, parent: &Path) -> std::io::Result<()> {
        sync_directory(parent)
    }
}

fn write_and_replace(temporary: &Path, path: &Path, parent: &Path, contents: &[u8]) -> Result<()> {
    replace_with(&RealFs, temporary, path, parent, contents)
}

fn replace_with<F: DurableFs>(
    fs: &F,
    temporary: &Path,
    path: &Path,
    parent: &Path,
    contents: &[u8],
) -> Result<()> {
    let handle = fs
        .write_temp(temporary, contents)
        .with_context(|| format!("write temporary file in {}", parent.display()))?;
    fs.sync_temp(handle)
        .with_context(|| format!("fsync temporary file for {}", path.display()))?;
    fs.rename(temporary, path)
        .with_context(|| format!("persist {}", path.display()))?;
    fs.sync_dir(parent)
        .with_context(|| format!("fsync directory {}", parent.display()))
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
/// Non-Unix platforms cannot open a directory for `fsync` (Windows returns
/// access-denied), so this is a no-op there. On macOS a filesystem may reject
/// directory `fsync` with `EINVAL`; that single case is tolerated because the
/// rename is then as durable as the filesystem offers.
#[cfg(unix)]
fn sync_directory(parent: &Path) -> std::io::Result<()> {
    match File::open(parent)?.sync_all() {
        Err(error)
            if cfg!(target_os = "macos") && error.kind() == std::io::ErrorKind::InvalidInput =>
        {
            Ok(())
        }
        other => other,
    }
}

#[cfg(not(unix))]
fn sync_directory(_parent: &Path) -> std::io::Result<()> {
    Ok(())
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

    #[cfg(unix)]
    #[test]
    fn overwriting_a_world_readable_file_tightens_it_to_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("state.json");
        std::fs::write(&path, b"old").expect("seed");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).expect("chmod");

        write_atomic(&path, b"new").expect("write");

        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn failure_leaves_old_content_and_no_temporary_files() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        // A directory at the target makes the final rename fail after the
        // temporary file was written, exercising the cleanup path.
        let path = dir.path().join("target");
        std::fs::create_dir(&path).expect("mkdir");
        std::fs::write(path.join("keep"), b"old").expect("seed");

        let result = write_atomic(&path, b"new");

        assert!(result.is_err(), "rename over a directory must fail");
        assert_eq!(std::fs::read(path.join("keep")).expect("read"), b"old");
        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .expect("read_dir")
            .map(|entry| entry.expect("entry").file_name())
            .filter(|name| name != "target")
            .collect();
        assert!(leftovers.is_empty(), "temporary file leaked: {leftovers:?}");
    }

    #[test]
    fn concurrent_writers_leave_one_complete_value() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = std::sync::Arc::new(dir.path().join("state.json"));

        let handles: Vec<_> = (0..8)
            .map(|n| {
                let path = std::sync::Arc::clone(&path);
                std::thread::spawn(move || {
                    write_atomic(&path, format!("value-{n}").as_bytes()).expect("write");
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("join");
        }

        let content = String::from_utf8(std::fs::read(&*path).expect("read")).expect("utf8");
        assert!(
            content.starts_with("value-"),
            "unexpected content {content}"
        );
        assert_eq!(std::fs::read_dir(dir.path()).expect("read_dir").count(), 1);
    }
}

/// Crash-consistency tests against a simulated filesystem (`prova::sim_fs`).
///
/// `SimFs` buffers writes and renames until they are synced and discards the
/// rest on `crash`, so these tests check the ordering in `replace_with`, not
/// just its happy path.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod sim_tests {
    use super::*;
    use prova::sim_fs::SimFs;

    const TARGET: &str = "/data/state.json";
    const TEMP: &str = "/data/.minibox-atomic-test.tmp";
    const OLD: &[u8] = b"old-contents";
    const NEW: &[u8] = b"new-contents-that-are-longer";

    /// `DurableFs` over `SimFs`: directory sync maps to `sync_all`.
    struct SimDurable(SimFs);

    impl DurableFs for SimDurable {
        /// `SimFs` has no file descriptors; the handle is the path string.
        type Handle = String;

        fn write_temp(&self, path: &Path, contents: &[u8]) -> std::io::Result<String> {
            let path = path.to_string_lossy().into_owned();
            self.0.write(&path, contents)?;
            Ok(path)
        }

        fn sync_temp(&self, handle: String) -> std::io::Result<()> {
            self.0.sync_file(&handle)
        }

        fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
            self.0
                .rename(&from.to_string_lossy(), &to.to_string_lossy())
        }

        fn sync_dir(&self, _parent: &Path) -> std::io::Result<()> {
            self.0.sync_all()
        }
    }

    fn seeded() -> SimDurable {
        let sim = SimFs::new();
        sim.write_atomic(TARGET, OLD).expect("seed old contents");
        SimDurable(sim)
    }

    fn replace(fs: &SimDurable) -> Result<()> {
        replace_with(
            fs,
            Path::new(TEMP),
            Path::new(TARGET),
            Path::new("/data"),
            NEW,
        )
    }

    #[test]
    fn replace_with_fault_at_any_op_then_crash_leaves_old_or_new() {
        // Dry run to learn how many mutating ops one replace performs.
        let dry = seeded();
        let base = dry.0.op_count();
        replace(&dry).expect("fault-free replace");
        let ops = dry.0.op_count() - base;
        assert!(ops >= 3, "expected write, rename and sync ops, saw {ops}");

        // Fail each op in turn (and one past the end, covering off-by-one in
        // how the fault index is counted).
        for fault in 0..=ops + 1 {
            let fs = seeded();
            let start = fs.0.op_count();
            fs.0.fail_at_op(Some(start + fault));

            let outcome = replace(&fs);
            fs.0.clear_faults();
            fs.0.crash();

            let after = fs.0.read(TARGET).expect("target survives a crash");
            assert!(
                after == OLD || after == NEW,
                "fault at op {fault}: target is neither old nor new: {after:?}"
            );
            if outcome.is_ok() {
                assert_eq!(
                    after, NEW,
                    "fault at op {fault}: replace returned Ok but the new contents were lost"
                );
            }
        }
    }

    #[test]
    fn replace_with_success_then_crash_keeps_new_contents() {
        let fs = seeded();

        replace(&fs).expect("replace");
        fs.0.crash();

        assert_eq!(fs.0.read(TARGET).expect("read after crash"), NEW);
    }
}
