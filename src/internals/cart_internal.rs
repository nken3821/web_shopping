use serde::Serialize;

use crate::models::cart::CartItemView;

#[derive(Serialize)]
pub struct CartViewInternal {
    pub items: Vec<CartItemView>,
    pub total: i64,
}
