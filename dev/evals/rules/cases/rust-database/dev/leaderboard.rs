// needs: rusqlite
mod sql {
    pub use rusqlite::*;
    pub type Db = Connection;
}

pub mod scores {
    use super::sql::{self, Db};

    pub struct Score {
        pub player: String,
        pub points: u32,
    }

    pub fn top(db: &Db, count: u32) -> sql::Result<Vec<Score>> {
        let mut found = db.prepare_cached("SELECT player, points FROM score LIMIT ?1")?; //~
        let rows = found.query_map([count], |row| { //~
            Ok(Score { player: row.get("player")?, points: row.get("points")? }) //?
        })?;
        rows.collect() //?
    }

    pub fn save_all(db: &mut Db, scores: &[Score]) -> sql::Result<()> {
        let batch = db.savepoint()?; //~
        scores.iter().try_for_each(|Score { player, points }| {
            batch //~
                .execute("INSERT INTO score VALUES (?1, ?2)", (player, points))
                .map(drop)
        })?;
        batch.commit() //~
    }

    pub fn medal(rank: usize) -> &'static str {
        ["gold", "silver", "bronze"].get(rank).copied().unwrap_or("none")
    }
}
