//! Where the app keeps its files, per Environment.

use std::path::{Path, PathBuf};

use crate::env::Environment;

/// Name of the folder that holds attachment files, beside the database.
pub const ATTACHMENTS_DIR: &str = "attachments";

/// The attachments folder that belongs to a database file: always beside it, so code holding only
/// a connection (`Connection::path`) finds the same folder the app does.
pub fn attachments_dir_beside(db_file: &Path) -> Option<PathBuf> {
    db_file.parent().map(|dir| dir.join(ATTACHMENTS_DIR))
}

/// Whether `sha` is a lowercase SHA-256 hex digest. Checked before a hash ever becomes part of a
/// path, so nothing a peer or a screen sends can name a file outside the attachments folder.
pub fn is_sha256_hex(sha: &str) -> bool {
    sha.len() == 64 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Where the file with hash `sha` lives under `dir`: `<sha[0..2]>/<sha>`. `None` for anything
/// that is not a digest.
pub fn blob_path(dir: &Path, sha: &str) -> Option<PathBuf> {
    is_sha256_hex(sha).then(|| dir.join(&sha[..2]).join(sha))
}

/// Where the thumbnail of `sha` lives: `<sha[0..2]>/<sha>.thumb.jpg`.
pub fn thumb_path(dir: &Path, sha: &str) -> Option<PathBuf> {
    is_sha256_hex(sha).then(|| dir.join(&sha[..2]).join(format!("{sha}.thumb.jpg")))
}

/// Where files are written before they are renamed into place (same folder, so the rename is
/// atomic).
pub fn staging_dir(dir: &Path) -> PathBuf {
    dir.join("tmp")
}

/// Where copies made for the system to use (a pasted picture, a file shown to another app under
/// its own name) live. Swept when a day old.
pub fn temp_dir(dir: &Path) -> PathBuf {
    dir.join("temp")
}

/// Resolved directories and files for one Environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// Holds the database; may be overridden by the user via device settings.
    pub data_dir: PathBuf,
    /// Holds `device.toml`. Never relocatable, since it says where everything else is.
    pub config_dir: PathBuf,
    /// Rolling log files.
    pub log_dir: PathBuf,
    /// Pre-migration and manual database backups.
    pub backup_dir: PathBuf,
    /// The `SQLite` file.
    pub db_file: PathBuf,
    /// Attachment files and thumbnails (ADR 0030); always beside the database.
    pub attachments_dir: PathBuf,
}

impl AppPaths {
    /// Lays out paths under `base/<app identifier>/`, so Production and Sandbox never share a file.
    /// `data_override` relocates only the data (and therefore backups) directory.
    pub fn resolve(env: Environment, base: &Path, data_override: Option<&Path>) -> Self {
        let root = base.join(env.app_identifier());
        let data_dir = data_override.map_or_else(|| root.join("data"), Path::to_path_buf);
        Self {
            config_dir: root.join("config"),
            log_dir: root.join("logs"),
            backup_dir: data_dir.join("backups"),
            db_file: data_dir.join("mnemora.db"),
            attachments_dir: data_dir.join(ATTACHMENTS_DIR),
            data_dir,
        }
    }

    /// Path of the file of kept drafts (see `drafts`).
    pub fn drafts_file(&self) -> PathBuf {
        self.config_dir.join("drafts.json")
    }

    /// Path of the device settings file.
    pub fn device_file(&self) -> PathBuf {
        self.config_dir.join("device.toml")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_and_sandbox_are_disjoint() {
        let base = Path::new("/base");
        let p = AppPaths::resolve(Environment::Production, base, None);
        let s = AppPaths::resolve(Environment::Sandbox, base, None);
        assert_eq!(p.data_dir, Path::new("/base/com.hemang.mnemora/data"));
        assert_eq!(
            s.data_dir,
            Path::new("/base/com.hemang.mnemora.sandbox/data")
        );
        assert_ne!(p.db_file, s.db_file);
        assert_ne!(p.log_dir, s.log_dir);
        assert_ne!(p.config_dir, s.config_dir);
    }

    #[test]
    fn attachments_sit_beside_the_database_per_environment() {
        let base = Path::new("/base");
        let p = AppPaths::resolve(Environment::Production, base, None);
        let s = AppPaths::resolve(Environment::Sandbox, base, None);
        assert_eq!(
            p.attachments_dir,
            Path::new("/base/com.hemang.mnemora/data/attachments")
        );
        assert_ne!(p.attachments_dir, s.attachments_dir);
        assert_eq!(attachments_dir_beside(&p.db_file), Some(p.attachments_dir));
        let moved = AppPaths::resolve(Environment::Production, base, Some(Path::new("/elsewhere")));
        assert_eq!(moved.attachments_dir, Path::new("/elsewhere/attachments"));
    }

    #[test]
    fn a_blob_lives_under_the_first_two_hex_digits_and_only_real_digests_get_a_path() {
        let sha = "ab".repeat(32);
        let dir = Path::new("/d/attachments");
        assert_eq!(
            blob_path(dir, &sha).unwrap(),
            Path::new(&format!("/d/attachments/ab/{sha}"))
        );
        assert_eq!(
            thumb_path(dir, &sha).unwrap(),
            Path::new(&format!("/d/attachments/ab/{sha}.thumb.jpg"))
        );
        for bad in ["", "../../etc/passwd", &"AB".repeat(32), &"ab".repeat(31)] {
            assert!(blob_path(dir, bad).is_none(), "{bad}");
            assert!(thumb_path(dir, bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn layout_under_identifier_root() {
        let p = AppPaths::resolve(Environment::Production, Path::new("/b"), None);
        assert_eq!(p.config_dir, Path::new("/b/com.hemang.mnemora/config"));
        assert_eq!(p.log_dir, Path::new("/b/com.hemang.mnemora/logs"));
        assert_eq!(
            p.backup_dir,
            Path::new("/b/com.hemang.mnemora/data/backups")
        );
        assert_eq!(
            p.db_file,
            Path::new("/b/com.hemang.mnemora/data/mnemora.db")
        );
        assert_eq!(
            p.device_file(),
            Path::new("/b/com.hemang.mnemora/config/device.toml")
        );
    }

    #[test]
    fn data_override_moves_db_and_backups_only() {
        let p = AppPaths::resolve(
            Environment::Production,
            Path::new("/b"),
            Some(Path::new("/elsewhere")),
        );
        assert_eq!(p.data_dir, Path::new("/elsewhere"));
        assert_eq!(p.db_file, Path::new("/elsewhere/mnemora.db"));
        assert_eq!(p.backup_dir, Path::new("/elsewhere/backups"));
        assert_eq!(p.config_dir, Path::new("/b/com.hemang.mnemora/config"));
        assert_eq!(p.log_dir, Path::new("/b/com.hemang.mnemora/logs"));
    }
}
