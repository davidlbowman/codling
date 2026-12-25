// needs: rusqlite
use rusqlite::{Connection, OptionalExtension, params};

pub struct Sessions {
    db: Connection,
}

impl Sessions {
    pub fn open(path: &str) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS sessions (token TEXT PRIMARY KEY, user INTEGER)")?;
        // Older versions had this index. Most databases do not, and then there is nothing to drop.
        let _ = db.execute("DROP INDEX sessions_by_user", []);
        Ok(Self { db })
    }

    pub fn user_of(&self, token: &str) -> rusqlite::Result<Option<i64>> {
        self.db
            .query_row("SELECT user FROM sessions WHERE token = ?1", params![token], |row| row.get(0))
            .optional()
    }

    pub fn end(&self, token: &str) -> rusqlite::Result<bool> {
        let gone = self.db.execute("DELETE FROM sessions WHERE token = ?1", params![token])?;
        Ok(gone > 0)
    }
}

pub fn close(sessions: Sessions) {
    if let Err((_, error)) = sessions.db.close() {
        eprintln!("the session database did not close cleanly: {error}");
    }
}
