use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateCaterogyRequest {
    pub parent_id: Option<i32>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCaterogyRequest {
    pub parent_id: Option<Option<i32>>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<Option<String>>,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
}
