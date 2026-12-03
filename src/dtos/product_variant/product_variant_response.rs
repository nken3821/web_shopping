use chrono::NaiveDateTime;
use rocket::serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ProductVariantResponse {
    pub id: i32,
    pub product_id: i32,
    pub sku: String,
    pub name: Option<String>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub stock_quantity: i32,
    pub attributes: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}
