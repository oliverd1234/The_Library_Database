use sqlx::MssqlPool;
use crate::models::User;

pub async fn create_entry(pool: &MssqlPool, user: User) -> Result<(), sqlx::Error> {
    // Build and execute the query
    sqlx::query("INSERT INTO users (name, age) VALUES (@p1, @p2)")
        .bind(user.name) // Binds the `name` field to @name
        .bind(user.age)  // Binds the `age` field to @age
        .execute(pool)
        .await?;
    Ok(())
}
