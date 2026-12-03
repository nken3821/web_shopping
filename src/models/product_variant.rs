use crate::models::product::Product;
use crate::schema::product_variants;
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Queryable, Selectable, Identifiable, Associations, Serialize)]
#[diesel(table_name = product_variants, belongs_to(Product))]
pub struct ProductVariant {
    pub id: i32,
    pub product_id: i32,
    pub sku: String,
    pub name: Option<String>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub stock_quantity: i32,
    pub attributes: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = product_variants)]
pub struct NewProductVariant {
    pub product_id: i32,
    pub sku: String,
    pub name: Option<String>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub stock_quantity: i32,
    pub attributes: Option<serde_json::Value>,
}

#[derive(AsChangeset)]
#[diesel(table_name = product_variants)]
pub struct UpdateProductVariant {
    pub product_id: Option<i32>,
    pub sku: Option<String>,
    pub name: Option<Option<String>>,
    pub price: Option<i64>,
    pub compare_at_price: Option<Option<i64>>,
    pub stock_quantity: Option<i32>,
    pub attributes: Option<Option<serde_json::Value>>,
    pub is_active: Option<bool>,
}

#[derive(Serialize)]
pub struct ProductWithProductVariant {
    pub product: Product,
    pub product_variants: Vec<ProductVariant>,
}
