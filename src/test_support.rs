//! Helpers shared by the unit tests.

use std::{
    fs,
    path::PathBuf,
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

/// A directory that tests may create files in.
///
/// `std::env::temp_dir()` is used when it is writable, which is the normal case
/// on every platform. Sandboxes and locked-down machines can expose a
/// `%TEMP%` that denies writes to child processes, so fall back to the Cargo
/// target directory rather than failing every test that needs a scratch file.
pub(crate) fn scratch_dir() -> &'static PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let system_temp = std::env::temp_dir();
        if can_write(&system_temp) {
            return system_temp;
        }

        let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"),
            PathBuf::from,
        );
        let dir = target.join("test-scratch");
        fs::create_dir_all(&dir).expect("failed to create the test scratch directory");
        dir
    })
}

/// A unique path inside [`scratch_dir`]; the file is not created.
pub(crate) fn scratch_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after UNIX epoch")
        .as_nanos();
    scratch_dir().join(format!("{nanos}-{name}"))
}

fn can_write(dir: &std::path::Path) -> bool {
    let probe = dir.join(format!("spread-write-probe-{}", std::process::id()));
    let writable = fs::write(&probe, b"probe").is_ok();
    let _ = fs::remove_file(&probe);
    writable
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratch_paths_share_one_directory() {
        let first = scratch_path("a.csv");
        let second = scratch_path("b.csv");
        assert_eq!(first.parent(), second.parent());
        assert_eq!(first.parent(), Some(scratch_dir().as_path()));
    }

    #[test]
    fn scratch_directory_accepts_writes() {
        let path = scratch_path("probe.txt");
        fs::write(&path, b"ok").expect("scratch directory should be writable");
        assert_eq!(fs::read(&path).unwrap(), b"ok");
        fs::remove_file(path).unwrap();
    }
}
