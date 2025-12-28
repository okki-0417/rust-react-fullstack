use serde::Serialize;

#[derive(Serialize)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
}
