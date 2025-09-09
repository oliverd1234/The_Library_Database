use actix_web::{post, web, HttpResponse, Responder};
use serde::Deserialize;
use sqlx::{query, mssql::MssqlPool, Row};

#[derive(Deserialize)]
pub struct ConceptRefInput {
    pub name: String,
    pub neo4jId: i64,
}

#[post("/sql/concept-reference")]
pub async fn insert_concept_ref(
    pool: web::Data<MssqlPool>,
    input: web::Json<ConceptRefInput>,
) -> impl Responder {
    let result = query(
    "INSERT INTO ConceptReference (concept_name, concept_neo4j_id) 
     VALUES (@p1, @p2); 
     SELECT CAST(SCOPE_IDENTITY() AS BIGINT) AS id;"
    )

    .bind(&input.name)
    .bind(input.neo4jId)
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(record) => {
            let id: i64 = record.try_get("id").unwrap_or(-1);
            HttpResponse::Ok().json(serde_json::json!({ "sqlId": id }))
        }
        Err(e) => {
            eprintln!("SQL insert error: {}", e);
            HttpResponse::InternalServerError().body("SQL insert failed")
        }
    }
}
