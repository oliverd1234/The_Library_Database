use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use neo4rs::Graph;
use sqlx::mssql::MssqlPool;
use std::sync::Arc;

mod neo4j_handler;
mod sql_handler;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Neo4j: local bolt address
    let neo4j = Arc::new(
        Graph::new("127.0.0.1:7687", "neo4j", "YourStrongNeo4jPassword")
            .await
            .expect("Failed to connect to Neo4j"),
    );

    // SQL: try multiple times in case SQL isn't ready yet
    let sql_pool = connect_with_retry().await;

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin("http://localhost:3000")
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(web::Data::from(neo4j.clone()))
            .app_data(web::Data::new(sql_pool.clone()))
            .service(neo4j_handler::create_concept)
            .service(sql_handler::insert_concept_ref)
    })
    .bind(("127.0.0.1", 8001))?
    .run()
    .await
}

// Retry logic for SQL connection
async fn connect_with_retry() -> MssqlPool {
    let mut attempts = 0;
    let max_attempts = 10;

    let conn_str = "sqlserver://sa:YourStrong(!)Password@localhost:1433/my_custom_db";

    loop {
        match MssqlPool::connect(conn_str).await {
            Ok(pool) => return pool,
            Err(e) => {
                attempts += 1;
                eprintln!("SQL connection attempt {} failed: {}", attempts, e);
                if attempts >= max_attempts {
                    panic!("Failed to connect to SQL Server after {} attempts: {}", attempts, e);
                }
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            }
        }
    }
}
