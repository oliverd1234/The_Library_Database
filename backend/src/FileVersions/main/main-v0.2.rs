use actix_web::{App, HttpServer};
use neo4rs::Graph;
use sqlx::mssql::MssqlPool;
use std::sync::Arc;

mod neo4j_handler;
mod sql_handler;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let neo4j = Arc::new(Graph::new("neo4j://neo4j:password@localhost:7687").await.unwrap());
    let sql_pool = MssqlPool::connect("sqlserver://user:password@localhost/database")
        .await
        .expect("SQL connection failed");

    HttpServer::new(move || {
        App::new()
            .app_data(actix_web::web::Data::from(neo4j.clone()))
            .app_data(actix_web::web::Data::new(sql_pool.clone()))
            .service(neo4j_handler::create_concept)
            .service(sql_handler::insert_concept_ref)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
