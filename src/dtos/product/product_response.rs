use chrono::NaiveDateTime;
use rocket::serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: i32,
    pub category_id: i32,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<NaiveDateTime>,
}
