// in home
// needs: rusqlite
use rusqlite::{Connection, Result, Transaction};
use std::path::Path;

pub struct Store(Connection);

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Ok(Self(conn))
    }

    pub fn names(&self) -> Result<Vec<String>> {
        let mut statement = self.0.prepare("SELECT name FROM recipe ORDER BY name")?;
        statement.query_map([], |row| row.get(0))?.collect()
    }

    pub fn rename(&mut self, from: &str, to: &str) -> Result<bool> {
        let tx = self.0.transaction()?;
        let changed = rename_in(&tx, from, to)?;
        tx.commit()?;
        Ok(changed == 1)
    }
}

fn rename_in(tx: &Transaction<'_>, from: &str, to: &str) -> Result<usize> {
    tx.execute("UPDATE recipe SET name = ?2 WHERE name = ?1", (from, to))
}
