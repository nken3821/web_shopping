use rocket::routes;

// For admin
use crate::routes::{
    create_caterogy, create_product, create_product_variant, create_user, delete_caterogy,
    delete_more_product_by_admin_user, delete_more_product_variant_by_admin_user,
    delete_more_user_by_admin, delete_product, delete_product_variant, delete_user, get_product,
    get_product_variant, get_product_variants, get_products, get_user, get_users, login, profile,
    register, update_caterogy, update_product, update_product_variant, update_profile, update_user,
};

// For user
use crate::routes::{
    add_product, create_address, create_address_by_user, delete_address, delete_address_by_user,
    delete_more_address_by_admin_user, delete_more_address_by_user, get_address, get_addresses,
    get_addresses_by_user, get_cart, get_caterogies, get_caterogy, get_product_by_user,
    get_product_variant_by_user, get_product_variants_by_user, get_products_by_user, remove_item,
    remove_items, update_address, update_address_by_user, update_item,
};

use crate::routes::get_activities;

mod config;
mod dtos;
mod enums;
mod guards;
mod interface;
mod internals;
mod models;
mod repository;
mod routes;
mod schema;
mod service;

#[rocket::main]
async fn main() {
    rocket::build()
        .manage(config::connect())
        .mount("/auth", routes![register, login])
        .mount(
            "/users",
            routes![
                get_users,
                get_user,
                delete_user,
                update_user,
                get_addresses,
                get_address,
                update_address,
                delete_address,
                create_user,
                create_address,
                delete_more_address_by_admin_user,
                delete_more_user_by_admin,
            ],
        )
        .mount(
            "/addresses",
            routes![
                get_addresses_by_user,
                update_address_by_user,
                delete_address_by_user,
                create_address_by_user,
                delete_more_address_by_user,
            ],
        )
        .mount(
            "/caterogies",
            routes![
                get_caterogies,
                get_caterogy,
                get_products_by_user,
                get_product_by_user,
            ],
        )
        .mount(
            "/products",
            routes![
                create_product_variant,
                update_product_variant,
                delete_more_product_variant_by_admin_user,
                delete_product_variant,
                get_product_variant,
                get_product_variants
            ],
        )
        .mount(
            "/cart",
            routes![
                add_product,
                get_cart,
                update_item,
                remove_item,
                remove_items
            ],
        )
        .mount("/historys", routes![get_activities])
        .mount("/", routes![profile, update_profile,])
        .mount(
            "/admin/caterogies",
            routes![
                create_caterogy,
                delete_caterogy,
                update_caterogy,
                create_product,
                update_product,
                delete_product,
                delete_more_product_by_admin_user,
                get_products,
                get_product,
            ],
        )
        .mount(
            "/admin/products",
            routes![get_product_variant_by_user, get_product_variants_by_user],
        )
        .launch()
        .await
        .unwrap();
}
