use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct User {
    pub name: String,
    pub age: i32,
}


#[derive(Debug)]
pub enum Value {
    String(String),
    Int(i32),
    Float(f64),
    Bool(bool),
}