use actix_web::{post, web, HttpResponse, Responder};
use neo4rs::{Graph, query};
use serde::Deserialize; // ✅ Needed for the derive macro
use serde_json::json;
use crate::logging::log_error;

#[derive(Deserialize)]
pub struct ConceptInput {
    pub name: String,
}

#[post("/neo4j/concept")]
pub async fn create_concept(
    input: web::Json<ConceptInput>,
    graph: web::Data<Graph>,
) -> impl Responder {
    let cypher = query("CREATE (c:Concept {name: $name}) RETURN id(c) AS conceptId")
    .param("name", input.name.clone());


    match graph.execute(cypher).await {
        Ok(mut result) => {
            if let Ok(row) = result.next().await {
                if let Some(row) = row {
                    let concept_id: i64 = row.get("conceptId").unwrap_or(-1);
                    HttpResponse::Ok().json(json!({ "neo4jId": concept_id }))
                } else {
                    HttpResponse::InternalServerError().body("No result from Neo4j")
                }
            } else {
                HttpResponse::InternalServerError().body("Failed to get result")
            }
        }
        Err(e) => {
        let log_msg = format!("Neo4j error while inserting concept '{}': {}", input.name, e);
        log_error(&log_msg);
        HttpResponse::InternalServerError().body("Neo4j query failed")
}

    }
}
