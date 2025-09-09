use sqlx::mssql::MssqlPoolOptions;
use dotenvy::dotenv;
use crate::db::create::create_entry;
mod models;
mod db;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    dotenv().ok();
    let database_url = "sqlserver://sa:YourStrong(!)Password@localhost:1433/master";

    let pool = MssqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    
 
    // Create a new user
    let user = models::User {
        name: "Static User".to_string(),
        age: 25,
    };

    create_entry(&pool, user).await?;
    println!("User successfully created!");

    Ok(())
}
