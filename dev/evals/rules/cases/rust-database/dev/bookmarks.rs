// needs: rusqlite
use rusqlite::{Connection, OptionalExtension, Result, params};

pub struct Bookmark {
    pub id: i64,
    pub url: String,
}

pub struct Bookmarks {
    conn: Connection,
}

impl Bookmarks {
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?; //~
        conn.execute_batch("CREATE TABLE IF NOT EXISTS bookmark (id INTEGER PRIMARY KEY, url TEXT)")?; //~
        Ok(Self { conn })
    }

    pub fn add(&self, url: &str) -> Result<Bookmark> {
        self.conn.execute("INSERT INTO bookmark (url) VALUES (?1)", params![url])?; //~
        let id = self.conn.last_insert_rowid(); //?
        Ok(Bookmark { id, url: url.to_owned() })
    }

    pub fn find(&self, id: i64) -> Result<Option<Bookmark>> {
        self.conn //~
            .query_row("SELECT url FROM bookmark WHERE id = ?1", [id], |row| {
                Ok(Bookmark { id, url: row.get(0)? }) //?
            })
            .optional()
    }
}
