CREATE TABLE ConceptReference (
    id INT IDENTITY(1,11) PRIMARY KEY,
    concept_name NVARCHAR(255) NOT NULL,
    concept_neo4j_id BIGINT NOT NULL UNIQUE
);

DROP TABLE IF EXISTS ConceptReference;

