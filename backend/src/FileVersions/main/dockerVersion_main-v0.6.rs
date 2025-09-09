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
    let neo4j = Arc::new(
        Graph::new("127.0.0.1:7687", "neo4j", "YourStrongNeo4jPassword")
            .await
            .expect("Failed to connect to Neo4j"),
    );

    
    // SQL Server connection
    let sql_pool = MssqlPool::connect("sqlserver://sa:YourStrong(!)Password@localhost:1433/my_custom_db")
        .await
        .expect("Failed to connect to SQL Server");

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
        .bind(("0.0.0.0", 8001))?
        .run()
        .await
}
