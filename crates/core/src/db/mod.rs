//! `SQLite` access: one file per Environment, opened with sane pragmas.

pub mod backup;
pub mod migrate;
pub mod scope;

use std::path::Path;
use std::sync::Arc;

pub use rusqlite::Connection;
use rusqlite::OpenFlags;
use rusqlite::functions::FunctionFlags;
pub use scope::Scope;

use crate::error::AppResult;
use crate::util::now_ms;

/// Where a connection reads wall-clock milliseconds from. The system clock unless a test swaps
/// it (see [`set_time_source`]), so tests can simulate clock skew between devices.
pub type TimeSource = Arc<dyn Fn() -> i64 + Send + Sync>;

/// The SQL function that serves the connection's time source.
const TIME_FUNCTION: &str = "mnemora_now";

/// Replaces the wall clock this connection stamps change-log records with.
pub fn set_time_source(conn: &Connection, source: TimeSource) -> AppResult<()> {
    conn.create_scalar_function(TIME_FUNCTION, 0, FunctionFlags::SQLITE_UTF8, move |_| {
        Ok(source())
    })?;
    Ok(())
}

/// The SQL function that says where this connection's attachment files are, when it was told.
const ATTACHMENTS_FUNCTION: &str = "mnemora_attachments_dir";

/// Tells the connection where the attachment files that belong to its database are. Only for a
/// database with no file beside which they could live (an in-memory one in a test): a file
/// database finds them on its own (see [`attachments_dir`]).
pub fn set_attachments_dir(conn: &Connection, dir: std::path::PathBuf) -> AppResult<()> {
    let dir = dir.to_string_lossy().into_owned();
    conn.create_scalar_function(
        ATTACHMENTS_FUNCTION,
        0,
        FunctionFlags::SQLITE_UTF8,
        move |_| Ok(dir.clone()),
    )?;
    Ok(())
}

/// Where the attachment files of the database `conn` is open on are: the folder it was told of,
/// else the one beside its file. `None` for an in-memory database that was told nothing.
pub fn attachments_dir(conn: &Connection) -> Option<std::path::PathBuf> {
    if let Ok(told) = conn.query_row(&format!("SELECT {ATTACHMENTS_FUNCTION}()"), [], |r| {
        r.get::<_, String>(0)
    }) {
        return Some(told.into());
    }
    conn.path()
        .and_then(|p| crate::paths::attachments_dir_beside(Path::new(p)))
}

/// Calls `notify` whenever a row of the change log is written (or rewritten) through this
/// connection. It fires before the transaction commits, so a listener should wait a moment
/// before reading. Replaces any earlier hook on the connection.
pub fn on_change_log_write(conn: &Connection, notify: impl Fn() + Send + 'static) -> AppResult<()> {
    conn.update_hook(Some(
        move |_action: rusqlite::hooks::Action, _db: &str, table: &str, _row: i64| {
            if table == "change_log" {
                notify();
            }
        },
    ))?;
    Ok(())
}

/// Wall-clock milliseconds as this connection's time source says; the system clock when none
/// was set.
pub fn physical_now(conn: &Connection) -> i64 {
    conn.query_row(&format!("SELECT {TIME_FUNCTION}()"), [], |r| r.get(0))
        .unwrap_or_else(|_| now_ms())
}

/// Opens (creating if needed) the database at `path` with WAL and foreign keys on.
pub fn open(path: &Path) -> AppResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut conn = Connection::open(path)?;
    // journal_mode returns a row, so it cannot go through `execute`.
    conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
    configure(&conn)?;
    write_transactions_wait_their_turn(&mut conn);
    Ok(conn)
}

/// Opens the database at `path` only if it already exists; never creates the file or its folder.
/// `Ok(None)` means there is no database yet. For readers that must not make one (the Todo
/// widget): the app alone creates and migrates.
pub fn open_existing(path: &Path) -> AppResult<Option<Connection>> {
    if !path.is_file() {
        return Ok(None);
    }
    let conn =
        Connection::open_with_flags(path, OpenFlags::default() - OpenFlags::SQLITE_OPEN_CREATE)?;
    configure(&conn)?;
    Ok(Some(conn))
}

/// Makes `conn.transaction()` take the write lock when it begins. A deferred transaction that
/// reads first and writes later fails at once with `SQLITE_BUSY` (the busy timeout does not apply)
/// when another connection committed in between, and Sync writes through a second connection;
/// beginning with the lock makes it wait its turn instead. Only for the connections that write.
fn write_transactions_wait_their_turn(conn: &mut Connection) {
    conn.set_transaction_behavior(rusqlite::TransactionBehavior::Immediate);
}

/// An in-memory database with the same pragmas that apply to memory databases; for tests.
pub fn open_in_memory() -> AppResult<Connection> {
    let conn = Connection::open_in_memory()?;
    configure(&conn)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> AppResult<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    // Another connection (e.g. a backup) may briefly hold a lock.
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    set_time_source(conn, Arc::new(now_ms))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attachments_folder_is_told_or_found_beside_the_file() {
        let memory = open_in_memory().unwrap();
        assert_eq!(attachments_dir(&memory), None);
        set_attachments_dir(&memory, "/x/attachments".into()).unwrap();
        assert_eq!(attachments_dir(&memory), Some("/x/attachments".into()));
        let dir = tempfile::tempdir().unwrap();
        let file = open(&dir.path().join("mnemora.db")).unwrap();
        // SQLite reports the real path (/private/var on macOS), so compare real paths.
        let found = attachments_dir(&file).unwrap();
        assert_eq!(found.file_name().unwrap(), "attachments");
        assert_eq!(
            found.parent().unwrap().canonicalize().unwrap(),
            dir.path().canonicalize().unwrap()
        );
    }

    fn pragma_string(conn: &Connection, name: &str) -> String {
        conn.query_row(&format!("PRAGMA {name}"), [], |r| {
            r.get::<_, rusqlite::types::Value>(0)
        })
        .map(|v| match v {
            rusqlite::types::Value::Integer(i) => i.to_string(),
            rusqlite::types::Value::Text(t) => t,
            other => format!("{other:?}"),
        })
        .unwrap()
    }

    #[test]
    fn file_db_uses_wal_and_foreign_keys() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open(&dir.path().join("deep/er/x.db")).unwrap();
        assert_eq!(pragma_string(&conn, "journal_mode"), "wal");
        assert_eq!(pragma_string(&conn, "foreign_keys"), "1");
    }

    #[test]
    fn a_transaction_holds_the_write_lock_from_its_start_so_a_second_connection_cannot_slip_in() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.db");
        let mut app = open(&path).unwrap();
        app.execute_batch("CREATE TABLE t(x)").unwrap();
        let other = open(&path).unwrap();
        other.busy_timeout(std::time::Duration::ZERO).unwrap();

        let tx = app.transaction().unwrap();
        tx.query_row("SELECT COUNT(*) FROM t", [], |r| r.get::<_, i64>(0))
            .unwrap();
        // Were the transaction deferred, this write would commit between the app's read and
        // its write, and the app's write would then fail with a snapshot error.
        assert!(other.execute("INSERT INTO t VALUES (1)", []).is_err());
        tx.execute("INSERT INTO t VALUES (2)", []).unwrap();
        tx.commit().unwrap();
    }

    #[test]
    fn the_change_log_hook_fires_for_that_table_only() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let conn = open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE change_log(x); CREATE TABLE other(x)")
            .unwrap();
        let hits = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&hits);
        on_change_log_write(&conn, move || {
            seen.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
        conn.execute("INSERT INTO other VALUES (1)", []).unwrap();
        assert_eq!(hits.load(Ordering::SeqCst), 0);
        conn.execute("INSERT INTO change_log VALUES (1)", [])
            .unwrap();
        conn.execute("UPDATE change_log SET x = 2", []).unwrap();
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn open_existing_returns_none_and_creates_nothing_for_a_missing_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("deep/er/x.db");
        assert!(open_existing(&missing).unwrap().is_none());
        assert!(!dir.path().join("deep").exists());
        assert!(!missing.exists());
    }

    #[test]
    fn open_existing_opens_a_database_made_by_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.db");
        open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE t(a); INSERT INTO t VALUES (7)")
            .unwrap();
        let conn = open_existing(&path).unwrap().unwrap();
        let a: i64 = conn.query_row("SELECT a FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(a, 7);
        assert_eq!(pragma_string(&conn, "foreign_keys"), "1");
    }

    #[test]
    fn in_memory_db_enforces_foreign_keys() {
        let conn = open_in_memory().unwrap();
        assert_eq!(pragma_string(&conn, "foreign_keys"), "1");
    }
}
