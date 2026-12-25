// needs: redis, tokio-postgres
use redis::Commands;
use tokio_postgres::GenericClient;

pub fn count_visit(cache: &mut redis::Connection, page: &str) -> redis::RedisResult<u64> {
    cache.incr(format!("visits:{page}"), 1) //?
}

pub async fn flush<C: GenericClient>(
    db: &C,
    visits: impl IntoIterator<Item = (String, i64)>,
) -> Result<u64, tokio_postgres::Error> {
    let mut written = 0;
    for (page, count) in visits {
        let save = async {
            db.execute("UPDATE page SET visits = visits + $2 WHERE path = $1", &[&page, &count]) //~
                .await
        };
        written += save.await?;
    }
    Ok(written)
}

pub fn busiest(visits: &[(String, i64)]) -> Option<&str> {
    visits.iter().max_by_key(|(_, count)| count).map(|(page, _)| page.as_str())
}
