//! A unit of work that is atomic and nests: the transaction a service opens for one change, which
//! becomes a savepoint when a caller already holds one. A command that makes several changes
//! (applying a Proposal that makes three Tasks, an Undo that reverses several records) opens a
//! `Scope` around the services, and everything rolls back together when any of them fails.

use std::ops::{Deref, DerefMut};

use rusqlite::Connection;

/// A transaction, or a savepoint inside the caller's transaction. Dropped without `commit`, it
/// rolls back. Reads as a [`Connection`].
///
/// The outermost scope begins with the write lock (`BEGIN IMMEDIATE`), as the connections that
/// write are set up to begin their transactions (see `db::open`).
pub struct Scope<'c> {
    conn: &'c mut Connection,
    /// Whether this scope began the transaction (else it is a savepoint inside the caller's).
    outer: bool,
    finished: bool,
}

impl<'c> Scope<'c> {
    /// Begins a scope on `conn`.
    pub fn begin(conn: &'c mut Connection) -> rusqlite::Result<Self> {
        let outer = conn.is_autocommit();
        conn.execute_batch(if outer {
            "BEGIN IMMEDIATE"
        } else {
            "SAVEPOINT mnemora_scope"
        })?;
        Ok(Self {
            conn,
            outer,
            finished: false,
        })
    }

    /// Keeps everything done in the scope (an inner scope's work is kept when the outer one
    /// commits).
    pub fn commit(mut self) -> rusqlite::Result<()> {
        self.conn.execute_batch(if self.outer {
            "COMMIT"
        } else {
            "RELEASE mnemora_scope"
        })?;
        self.finished = true;
        Ok(())
    }
}

impl Deref for Scope<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.conn
    }
}

impl DerefMut for Scope<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        self.conn
    }
}

impl Drop for Scope<'_> {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        // Best effort: the error that led to the drop is the one to report.
        let _ = self.conn.execute_batch(if self.outer {
            "ROLLBACK"
        } else {
            "ROLLBACK TO mnemora_scope; RELEASE mnemora_scope"
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE t(n INTEGER)").unwrap();
        conn
    }

    fn count(conn: &Connection) -> i64 {
        conn.query_row("SELECT COUNT(*) FROM t", [], |r| r.get(0))
            .unwrap()
    }

    fn add(conn: &mut Connection, n: i64, keep: bool) -> rusqlite::Result<()> {
        let scope = Scope::begin(conn)?;
        scope.execute("INSERT INTO t VALUES (?1)", [n])?;
        if keep {
            scope.commit()
        } else {
            Ok(())
        }
    }

    #[test]
    fn a_scope_on_its_own_commits_or_rolls_back() {
        let mut conn = db();
        add(&mut conn, 1, true).unwrap();
        add(&mut conn, 2, false).unwrap();
        assert_eq!(count(&conn), 1);
    }

    #[test]
    fn scopes_inside_a_scope_commit_and_roll_back_with_it() {
        let mut conn = db();
        {
            let mut outer = Scope::begin(&mut conn).unwrap();
            add(&mut outer, 1, true).unwrap();
            add(&mut outer, 2, false).unwrap();
            add(&mut outer, 3, true).unwrap();
            assert_eq!(count(&outer), 2);
            // Dropped: the inner scopes that were kept go with it.
        }
        assert_eq!(count(&conn), 0);
        {
            let mut outer = Scope::begin(&mut conn).unwrap();
            add(&mut outer, 4, true).unwrap();
            add(&mut outer, 5, true).unwrap();
            outer.commit().unwrap();
        }
        assert_eq!(count(&conn), 2);
    }
}
