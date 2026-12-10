use crate::dtos::cart_request::{AddToCartRequest, DeleteCartItemsRequest, UpdateCartItemRequest};
use crate::dtos::cart_response::CartViewResponse;
use crate::guards::auth_guard::AuthenticatedUser;
use crate::interface::Args;
use crate::routes::CART_REPO;
use crate::{config::Connection, service::CartService};
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{delete, get, patch, post};

#[post("/items", format = "json", data = "<data>")]
pub fn add_product(
    user: AuthenticatedUser,
    data: Json<AddToCartRequest>,
    connection: Connection,
) -> Result<(), Status> {
    let mut connection = connection.0;

    let data = data.into_inner();

    let args = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(user.user_id),
        target_id: Some(data.variant_id),
        ..Default::default()
    };

    let cart_ser = CartService::new(CART_REPO);

    cart_ser
        .add_to_cart(args, data.quantity, &mut connection)
        .map_err(|error| error.status())
}

#[get("/")]
pub fn get_cart(
    user: AuthenticatedUser,
    connection: Connection,
) -> Result<Json<CartViewResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(user.user_id),
        ..Default::default()
    };

    let cart_ser = CartService::new(CART_REPO);

    cart_ser
        .get_price_and_cart_items(args, &mut connection)
        .map(|cart_view| {
            Json(CartViewResponse {
                items: cart_view.items,
                total: cart_view.total,
            })
        })
        .map_err(|error| error.status())
}

#[patch("/items/<item_id>", format = "json", data = "<data>")]
pub fn update_item(
    user: AuthenticatedUser,
    item_id: i32,
    data: Json<UpdateCartItemRequest>,
    connection: Connection,
) -> Result<Json<CartViewResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        target_id: Some(item_id),
        ..Default::default()
    };

    let data = data.into_inner();

    let cart_ser = CartService::new(CART_REPO);

    cart_ser
        .update_cart_item(args, data.quantity, &mut connection)
        .map(|cart_view| {
            Json(CartViewResponse {
                items: cart_view.items,
                total: cart_view.total,
            })
        })
        .map_err(|error| error.status())
}

#[delete("/items/<item_id>")]
pub fn remove_item(
    user: AuthenticatedUser,
    item_id: i32,
    connection: Connection,
) -> Result<Status, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(user.user_id),
        target_id: Some(item_id),
        ..Default::default()
    };

    CartService::new(CART_REPO)
        .delete_cart_item(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}

#[delete("/items", format = "json", data = "<data>")]
pub fn remove_items(
    user: AuthenticatedUser,
    data: Json<DeleteCartItemsRequest>,
    connection: Connection,
) -> Result<Status, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(user.user_id),
        targets_id: Some(data.into_inner().targets_id),
        ..Default::default()
    };

    CartService::new(CART_REPO)
        .delete_more_cart_items(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}
