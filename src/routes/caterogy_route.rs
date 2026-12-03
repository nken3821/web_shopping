use crate::dtos::category_request::{CreateCaterogyRequest, UpdateCaterogyRequest};
use crate::dtos::category_response::CategoryResponse;
use crate::guards::auth_guard::{AdminUser, AuthenticatedUser};
use crate::interface::{Args, BaseService};
use crate::routes::CATEROGY_REPO;
use crate::service::category_service::{CategoryCreateArgs, CategoryUpdateArgs};
use crate::{config::Connection, service::CategoryService};
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{delete, get, post, put};

#[post("/", format = "json", data = "<data>")]
pub fn create_caterogy(
    user: AdminUser,
    data: Json<CreateCaterogyRequest>,
    connectin: Connection,
) -> Result<Json<CategoryResponse>, Status> {
    let mut connection = connectin.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        ..Default::default()
    };

    let cateroyg_ser = CategoryService::new(CATEROGY_REPO);

    let data = data.into_inner();

    let model_input = CategoryCreateArgs {
        parent_id: data.parent_id,
        name: data.name,
        slug: data.slug,
        description: data.description,
    };

    cateroyg_ser
        .create(model_input, args, &mut connection)
        .map(|caterogy| {
            Json(CategoryResponse {
                id: caterogy.id,
                parent_id: caterogy.parent_id,
                name: caterogy.name,
                slug: caterogy.slug,
                description: caterogy.description,
                sort_order: caterogy.sort_order,
                is_active: caterogy.is_active,
                created_at: caterogy.created_at.to_string(),
                updated_at: caterogy.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}

#[put("/<target_id>", format = "json", data = "<data>")]
pub fn update_caterogy(
    target_id: i32,
    user: AdminUser,
    connection: Connection,
    data: Json<UpdateCaterogyRequest>,
) -> Result<Json<CategoryResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let caterogy_ser = CategoryService::new(CATEROGY_REPO);

    let data = data.into_inner();

    let model_input = CategoryUpdateArgs {
        parent_id: data.parent_id,
        name: data.name,
        slug: data.slug,
        description: data.description,
        sort_order: data.sort_order,
        is_active: data.is_active,
    };

    caterogy_ser
        .update(model_input, args, &mut connection)
        .map(|caterogy| {
            Json(CategoryResponse {
                id: caterogy.id,
                parent_id: caterogy.parent_id,
                name: caterogy.name,
                slug: caterogy.slug,
                description: caterogy.description,
                sort_order: caterogy.sort_order,
                is_active: caterogy.is_active,
                created_at: caterogy.created_at.to_string(),
                updated_at: caterogy.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}

#[delete("/<target_id>")]
pub fn delete_caterogy(
    target_id: i32,
    user: AdminUser,
    connection: Connection,
) -> Result<Status, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.0.user_id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let caterogy_ser = CategoryService::new(CATEROGY_REPO);

    caterogy_ser
        .delete(args, &mut connection)
        .map(|_| Status::NoContent)
        .map_err(|error| error.status())
}

#[get("/")]
pub fn get_caterogies(
    user: AuthenticatedUser,
    connection: Connection,
) -> Result<Json<Vec<CategoryResponse>>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        ..Default::default()
    };

    let caterogy_ser = CategoryService::new(CATEROGY_REPO);

    caterogy_ser
        .get_all(args, &mut connection)
        .map(|caterogies| {
            Json(
                caterogies
                    .into_iter()
                    .map(|caterogy| CategoryResponse {
                        id: caterogy.id,
                        parent_id: caterogy.parent_id,
                        name: caterogy.name,
                        slug: caterogy.slug,
                        description: caterogy.description,
                        sort_order: caterogy.sort_order,
                        is_active: caterogy.is_active,
                        created_at: caterogy.created_at.to_string(),
                        updated_at: caterogy.updated_at.to_string(),
                    })
                    .collect(),
            )
        })
        .map_err(|error| error.status())
}

#[get("/<target_id>")]
pub fn get_caterogy(
    user: AuthenticatedUser,
    target_id: i32,
    connection: Connection,
) -> Result<Json<CategoryResponse>, Status> {
    let mut connection = connection.0;

    let args = Args {
        actor_id: Some(user.user_id),
        target_id: Some(target_id),
        ..Default::default()
    };

    let category_ser = CategoryService::new(CATEROGY_REPO);

    category_ser
        .get_by_id(args, &mut connection)
        .map(|caterogy| {
            Json(CategoryResponse {
                id: caterogy.id,
                parent_id: caterogy.parent_id,
                name: caterogy.name,
                slug: caterogy.slug,
                description: caterogy.description,
                sort_order: caterogy.sort_order,
                is_active: caterogy.is_active,
                created_at: caterogy.created_at.to_string(),
                updated_at: caterogy.updated_at.to_string(),
            })
        })
        .map_err(|error| error.status())
}
