use actix_web::{App, HttpServer, web};
use actix_cors::Cors;
use neo4rs::Graph;
use sqlx::mssql::MssqlPool;
use std::sync::Arc;

mod neo4j_handler;
mod sql_handler;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Neo4j connection
   let sql_pool = MssqlPool::connect("sqlserver://sa:YourStrong(!)Password@localhost:1433/my_custom_db")
    .await
    .expect("Failed to connect to SQL Server");

    let neo4j = Arc::new(
        Graph::new("127.0.0.1:7687", "neo4j", "YourStrongNeo4jPassword")
            .await
            .expect("Failed to connect to Neo4j"),
    );

}
