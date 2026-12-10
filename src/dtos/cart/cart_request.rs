use serde::Deserialize;

#[derive(Deserialize)]
pub struct AddToCartRequest {
    pub variant_id: i32,
    pub quantity: i32,
}

#[derive(Deserialize)]
pub struct UpdateCartItemRequest {
    pub quantity: i32,
}

#[derive(Debug, Deserialize)]
pub struct DeleteCartItemsRequest {
    pub targets_id: Vec<i32>,
}
