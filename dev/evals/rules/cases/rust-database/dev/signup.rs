// needs: sqlx
use sqlx::PgPool;

#[derive(Debug, sqlx::FromRow)] //?
pub struct Account {
    pub id: i64,
    pub email: String,
}

pub fn normalize(email: &str) -> Option<String> {
    let email = email.trim().to_lowercase();
    email.contains('@').then_some(email)
}

pub async fn sign_up(pool: &PgPool, email: &str) -> Result<Option<Account>, sqlx::Error> {
    let Some(email) = normalize(email) else {
        return Ok(None);
    };
    let mut tx = pool.begin().await?; //~
    let account: Account =
        sqlx::query_as("INSERT INTO account (email) VALUES ($1) RETURNING id, email") //~
            .bind(&email)
            .fetch_one(&mut *tx)
            .await?;
    sqlx::query("INSERT INTO welcome_mail (account_id) VALUES ($1)") //~
        .bind(account.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?; //~
    Ok(Some(account))
}
