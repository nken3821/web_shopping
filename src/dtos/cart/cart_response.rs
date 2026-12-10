use serde::Serialize;

use crate::models::cart::CartItemView;

#[derive(Serialize)]
pub struct CartViewResponse {
    pub items: Vec<CartItemView>,
    pub total: i64,
}
