use crate::models::{ProductVariant, User};
use crate::schema::{cart_items, carts};
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::Serialize;

#[derive(Queryable, Selectable, Identifiable, Associations, Serialize)]
#[diesel(table_name = carts, belongs_to(User))]
pub struct Cart {
    pub id: i32,
    pub user_id: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Serialize)]
#[diesel(table_name = cart_items, belongs_to(Cart), belongs_to(ProductVariant, foreign_key = variant_id))]
pub struct CartItem {
    pub id: i32,
    pub cart_id: i32,
    pub variant_id: i32,
    pub quantity: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Queryable, Serialize)]
pub struct CartItemView {
    pub item_id: i32,
    pub variant_id: i32,
    pub product_name: String,
    pub variant_name: Option<String>,
    pub price: i64,
    pub quantity: i32,
    pub stock_quantity: i32,
}
