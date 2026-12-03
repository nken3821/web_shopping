use rocket::{delete, get, http::Status, post, put, serde::json::Json};

use crate::{
    config::Connection,
    dtos::{
        product_request::{CreateProductRequest, DeleteProductsRequest, UpdateProductRequest},
        product_response::ProductResponse,
    },
    guards::auth_guard::{AdminUser, AuthenticatedUser},
    interface::{Args, BaseService},
    routes::PRODUCT_REPO,
    service::{
        ProductService,
        product_service::{ProductCreateArgs, ProductUpdateArgs},
    },
};

#[post("/<id>/products", format = "json", data = "<data>")]
pub fn create_product(
    id: i32,
    user: AdminUser,
    data: Json<CreateProductRequest>,
    connection: Connection,
) -> Result<Json<ProductResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    let data = data.into_inner();

    let model_input = ProductCreateArgs {
        category_id: id,
        name: data.name,
        slug: data.slug,
        description: data.description,
        brand: data.brand,
        status: data.status,
    };

    product_ser
        .create(model_input, args, &mut connection)
        .map(|product| {
            Json(ProductResponse {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at.to_string(),
                updated_at: product.updated_at.to_string(),
                deleted_at: product.deleted_at,
            })
        })
        .map_err(|error| error.status())
}

#[get("/<id>/products")]
pub fn get_products(
    id: i32,
    user: AdminUser,
    connection: Connection,
) -> Result<Json<Vec<ProductResponse>>, Status> {
    let mut connection = connection.0;

    let agrs = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    product_ser
        .get_all(agrs, &mut connection)
        .map(|products| {
            Json(
                products
                    .into_iter()
                    .map(|product| ProductResponse {
                        id: product.id,
                        category_id: product.category_id,
                        name: product.name,
                        slug: product.slug,
                        description: product.description,
                        brand: product.brand,
                        status: product.status,
                        created_at: product.created_at.to_string(),
                        updated_at: product.updated_at.to_string(),
                        deleted_at: product.deleted_at,
                    })
                    .collect(),
            )
        })
        .map_err(|error| error.status())
}

#[get("/<id>/products/<target_id>")]
pub fn get_product(
    id: i32,
    target_id: i32,
    user: AdminUser,
    connection: Connection,
) -> Result<Json<ProductResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    product_ser
        .get_by_id(args, &mut connection)
        .map(|product| {
            Json(ProductResponse {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at.to_string(),
                updated_at: product.updated_at.to_string(),
                deleted_at: product.deleted_at,
            })
        })
        .map_err(|error| error.status())
}

#[delete("/<id>/products/<target_id>")]
pub fn delete_product(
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

    let product_ser = ProductService::new(PRODUCT_REPO);

    product_ser
        .delete(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}

#[put("/<id>/products/<target_id>", format = "json", data = "<data>")]
pub fn update_product(
    id: i32,
    target_id: i32,
    user: AdminUser,
    connection: Connection,
    data: Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    let data = data.into_inner();

    let model_input = ProductUpdateArgs {
        category_id: data.category_id,
        name: data.name,
        slug: data.slug,
        description: data.description,
        brand: data.brand,
        status: data.status,
    };

    product_ser
        .update(model_input, args, &mut connection)
        .map(|product| {
            Json(ProductResponse {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at.to_string(),
                updated_at: product.updated_at.to_string(),
                deleted_at: product.deleted_at,
            })
        })
        .map_err(|error| error.status())
}

#[delete("/<id>/products", format = "json", data = "<data>")]
pub fn delete_more_product_by_admin_user(
    id: i32,
    user: AdminUser,
    connection: Connection,
    data: Json<DeleteProductsRequest>,
) -> Result<Status, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        middle_id: Some(id),
        targets_id: Some(data.into_inner().targets_id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    product_ser
        .delete_more_model(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}

#[get("/<id>/products")]
pub fn get_products_by_user(
    id: i32,
    user: AuthenticatedUser,
    connection: Connection,
) -> Result<Json<Vec<ProductResponse>>, Status> {
    let mut connection = connection.0;

    let agrs = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    product_ser
        .get_all(agrs, &mut connection)
        .map(|products| {
            Json(
                products
                    .into_iter()
                    .map(|product| ProductResponse {
                        id: product.id,
                        category_id: product.category_id,
                        name: product.name,
                        slug: product.slug,
                        description: product.description,
                        brand: product.brand,
                        status: product.status,
                        created_at: product.created_at.to_string(),
                        updated_at: product.updated_at.to_string(),
                        deleted_at: product.deleted_at,
                    })
                    .collect(),
            )
        })
        .map_err(|error| error.status())
}

#[get("/<id>/products/<target_id>")]
pub fn get_product_by_user(
    id: i32,
    target_id: i32,
    user: AuthenticatedUser,
    connection: Connection,
) -> Result<Json<ProductResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        middle_id: Some(id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let product_ser = ProductService::new(PRODUCT_REPO);

    product_ser
        .get_by_id(args, &mut connection)
        .map(|product| {
            Json(ProductResponse {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at.to_string(),
                updated_at: product.updated_at.to_string(),
                deleted_at: product.deleted_at,
            })
        })
        .map_err(|error| error.status())
}
