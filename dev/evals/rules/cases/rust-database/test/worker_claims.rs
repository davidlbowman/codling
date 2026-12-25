// needs: deadpool-postgres, tokio-postgres
use deadpool_postgres::{Pool, PoolError};
use tokio_postgres::Row;

pub struct Claim {
    pub job: i64,
    pub payload: String,
}

impl From<Row> for Claim {
    fn from(row: Row) -> Self {
        Self { job: row.get("id"), payload: row.get("payload") } //?
    }
}

pub async fn claim(pool: &Pool, worker: &str) -> Result<Option<Claim>, PoolError> {
    let client = pool.get().await?; //~
    let statement = client //~
        .prepare_cached(
            "UPDATE job SET worker = $1 WHERE id = (
                SELECT id FROM job WHERE worker IS NULL LIMIT 1 FOR UPDATE SKIP LOCKED
            ) RETURNING id, payload",
        )
        .await?;
    let claimed = client.query_opt(&statement, &[&worker]).await?; //~
    Ok(claimed.map(Claim::from))
}

pub async fn finish(pool: &Pool, claims: Vec<Claim>) -> Result<(), PoolError> {
    let mut client = pool.get().await?; //~
    let work = client.transaction().await?; //~
    for Claim { job, .. } in claims {
        work.execute("DELETE FROM job WHERE id = $1", &[&job]).await?; //~
    }
    Ok(work.commit().await?) //~
}
