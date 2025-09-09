use sqlx::MssqlPool;
use crate::models::User;

pub async fn read_entries(pool: &MssqlPool) -> Result<Vec<User>, sqlx::Error> {
    let rows = sqlx::query_as::<_, User>("SELECT id, name, age FROM users")
        .fetch_all(pool)
        .await?;
    Ok(rows)
}
