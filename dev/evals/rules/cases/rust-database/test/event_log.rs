// in home
// needs: tokio-postgres, tokio
use tokio_postgres::{Client, Error, NoTls};

pub struct EventLog {
    client: Client,
}

impl EventLog {
    pub async fn connect(url: &str) -> Result<Self, Error> {
        let (client, connection) = tokio_postgres::connect(url, NoTls).await?;
        tokio::spawn(connection);
        Ok(Self { client })
    }

    pub async fn append(&self, stream: &str, body: &str) -> Result<i64, Error> {
        let row = self
            .client
            .query_one(
                "INSERT INTO event (stream, body) VALUES ($1, $2) RETURNING position",
                &[&stream, &body],
            )
            .await?;
        Ok(row.get(0))
    }
}
