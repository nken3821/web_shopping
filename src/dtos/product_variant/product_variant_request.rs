use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateProductVariantRequest {
    pub sku: String,
    pub name: Option<String>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub stock_quantity: i32,
    pub attributes: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductVariantRequest {
    pub product_id: Option<i32>,
    pub sku: Option<String>,
    pub name: Option<Option<String>>,
    pub price: Option<i64>,
    pub compare_at_price: Option<Option<i64>>,
    pub stock_quantity: Option<i32>,
    pub attributes: Option<Option<serde_json::Value>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteProductVariantsRequest {
    pub targets_id: Vec<i32>,
}
