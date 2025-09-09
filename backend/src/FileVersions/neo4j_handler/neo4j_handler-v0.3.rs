use actix_web::{post, web, HttpResponse, Responder};
use neo4rs::{Graph, query};
use serde::Deserialize; // ✅ Needed for the derive macro
use serde_json::json;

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
        .param("name", &input.name);

    match graph.execute(cypher).await {
        Ok(mut result) => {
            if let Ok(row) = result.next().await {
                if let Some(row) = row {
                    let concept_id: i64 = row.get("conceptId").unwrap_or(-1);
                    HttpResponse::Ok().json(serde_json::json!({ "neo4jId": concept_id }))
                } else {
                    HttpResponse::InternalServerError().body("No result from Neo4j")
                }
            } else {
                HttpResponse::InternalServerError().body("Failed to get result")
            }
        }
        Err(e) => {
            eprintln!("Neo4j error: {}", e);
            HttpResponse::InternalServerError().body("Neo4j query failed")
        }
    }
}
