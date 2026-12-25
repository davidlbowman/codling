// needs: sqlx, futures
use futures::TryStreamExt;
use sqlx::postgres::{PgPoolOptions, PgRow};
use sqlx::{Executor, Postgres, Row};
use std::collections::BTreeMap;

pub async fn load<'e, E>(db: E) -> Result<BTreeMap<String, bool>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let select = sqlx::query("SELECT name, enabled FROM flag"); //?
    let mut rows = select.fetch(db); //~
    let mut flags = BTreeMap::new();
    while let Some(row) = rows.try_next().await? { //~
        let (name, enabled) = flag(&row)?;
        flags.insert(name, enabled);
    }
    Ok(flags)
}

fn flag(row: &PgRow) -> Result<(String, bool), sqlx::Error> {
    Ok((row.try_get("name")?, row.try_get("enabled")?)) //?
}

pub async fn start(url: &str) -> Result<BTreeMap<String, bool>, sqlx::Error> {
    let options = PgPoolOptions::new().max_connections(4); //?
    let pool = options.connect(url).await?; //~
    load(&pool).await
}

pub fn enabled(flags: &BTreeMap<String, bool>, name: &str) -> bool {
    flags.get(name).copied().unwrap_or(false)
}
