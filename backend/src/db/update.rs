use sqlx::MssqlPool;

pub async fn update_entry(pool: &MssqlPool, id: i32, new_name: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET name = ? WHERE id = ?")
        .bind(new_name)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
