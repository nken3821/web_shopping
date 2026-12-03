use rocket::{delete, get, http::Status, post, put, serde::json::Json};

use crate::{
    config::Connection,
    dtos::{
        product_variant_request::{
            CreateProductVariantRequest, DeleteProductVariantsRequest, UpdateProductVariantRequest,
        },
        product_variant_response::ProductVariantResponse,
    },
    guards::auth_guard::{AdminUser, AuthenticatedUser},
    interface::{Args, BaseService},
    routes::PRODUCT_VARIANT_REPO,
    service::{
        ProductVariantService,
        product_variant_service::{ProductVariantCreateArgs, ProductVariantUpdateArgs},
    },
};

#[post("/<id>/product_variants", format = "json", data = "<data>")]
pub fn create_product_variant(
    id: i32,
    user: AdminUser,
    data: Json<CreateProductVariantRequest>,
    connection: Connection,
) -> Result<Json<ProductVariantResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    let data = data.into_inner();

    let model_input = ProductVariantCreateArgs {
        product_id: id,
        sku: data.sku,
        name: data.name,
        price: data.price,
        compare_at_price: data.compare_at_price,
        stock_quantity: data.stock_quantity,
        attributes: data.attributes,
    };

    product_variant_ser
        .create(model_input, args, &mut connection)
        .map(|product_variant| {
            Json(ProductVariantResponse {
                id: product_variant.id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at.to_string(),
                updated_at: product_variant.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}

#[get("/<id>/product_variants")]
pub fn get_product_variants(
    id: i32,
    user: AdminUser,
    connection: Connection,
) -> Result<Json<Vec<ProductVariantResponse>>, Status> {
    let mut connection = connection.0;

    let agrs = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    product_variant_ser
        .get_all(agrs, &mut connection)
        .map(|products| {
            Json(
                products
                    .into_iter()
                    .map(|product_variant| ProductVariantResponse {
                        id: product_variant.id,
                        product_id: product_variant.product_id,
                        sku: product_variant.sku,
                        name: product_variant.name,
                        price: product_variant.price,
                        compare_at_price: product_variant.compare_at_price,
                        stock_quantity: product_variant.stock_quantity,
                        attributes: product_variant.attributes,
                        is_active: product_variant.is_active,
                        created_at: product_variant.created_at.to_string(),
                        updated_at: product_variant.updated_at.to_string(),
                    })
                    .collect(),
            )
        })
        .map_err(|error| error.status())
}

#[get("/<id>/product_variants/<target_id>")]
pub fn get_product_variant(
    id: i32,
    target_id: i32,
    user: AdminUser,
    connection: Connection,
) -> Result<Json<ProductVariantResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    product_variant_ser
        .get_by_id(args, &mut connection)
        .map(|product_variant| {
            Json(ProductVariantResponse {
                id: product_variant.id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at.to_string(),
                updated_at: product_variant.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}

#[delete("/<id>/product_variants/<target_id>")]
pub fn delete_product_variant(
    id: i32,
    target_id: i32,
    user: AdminUser,
    connection: Connection,
) -> Result<Status, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    product_variant_ser
        .delete(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}

#[put("/<id>/product_variants/<target_id>", format = "json", data = "<data>")]
pub fn update_product_variant(
    id: i32,
    target_id: i32,
    user: AdminUser,
    connection: Connection,
    data: Json<UpdateProductVariantRequest>,
) -> Result<Json<ProductVariantResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    let data = data.into_inner();

    let model_input = ProductVariantUpdateArgs {
        product_id: data.product_id,
        sku: data.sku,
        name: data.name,
        price: data.price,
        compare_at_price: data.compare_at_price,
        stock_quantity: data.stock_quantity,
        attributes: data.attributes,
        is_active: data.is_active,
    };

    product_variant_ser
        .update(model_input, args, &mut connection)
        .map(|product_variant| {
            Json(ProductVariantResponse {
                id: product_variant.id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at.to_string(),
                updated_at: product_variant.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}

#[delete("/<id>/product_variants", format = "json", data = "<data>")]
pub fn delete_more_product_variant_by_admin_user(
    id: i32,
    user: AdminUser,
    connection: Connection,
    data: Json<DeleteProductVariantsRequest>,
) -> Result<Status, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        targets_id: Some(data.into_inner().targets_id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    product_variant_ser
        .delete_more_model(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}

#[get("/<id>/product_variants")]
pub fn get_product_variants_by_user(
    id: i32,
    user: AuthenticatedUser,
    connection: Connection,
) -> Result<Json<Vec<ProductVariantResponse>>, Status> {
    let mut connection = connection.0;

    let agrs = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    product_variant_ser
        .get_all(agrs, &mut connection)
        .map(|products| {
            Json(
                products
                    .into_iter()
                    .map(|product_variant| ProductVariantResponse {
                        id: product_variant.id,
                        product_id: product_variant.product_id,
                        sku: product_variant.sku,
                        name: product_variant.name,
                        price: product_variant.price,
                        compare_at_price: product_variant.compare_at_price,
                        stock_quantity: product_variant.stock_quantity,
                        attributes: product_variant.attributes,
                        is_active: product_variant.is_active,
                        created_at: product_variant.created_at.to_string(),
                        updated_at: product_variant.updated_at.to_string(),
                    })
                    .collect(),
            )
        })
        .map_err(|error| error.status())
}

#[get("/<id>/product_variants/<target_id>")]
pub fn get_product_variant_by_user(
    id: i32,
    target_id: i32,
    user: AuthenticatedUser,
    connection: Connection,
) -> Result<Json<ProductVariantResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_variant_ser = ProductVariantService::new(PRODUCT_VARIANT_REPO);

    product_variant_ser
        .get_by_id(args, &mut connection)
        .map(|product_variant| {
            Json(ProductVariantResponse {
                id: product_variant.id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at.to_string(),
                updated_at: product_variant.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}
