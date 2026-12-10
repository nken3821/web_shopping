pub mod activity_log_route;
pub mod address_route;
pub mod auth_route;
pub mod cart_route;
pub mod caterogy_route;
pub mod product_route;
pub mod product_variant_route;
pub mod user_route;

pub use activity_log_route::get_activities;
pub use address_route::{
    create_address, create_address_by_user, delete_address, delete_address_by_user,
    delete_more_address_by_admin_user, delete_more_address_by_user, get_address, get_addresses,
    get_addresses_by_user, update_address, update_address_by_user,
};
pub use auth_route::{login, register};
pub use cart_route::{add_product, get_cart, remove_item, remove_items, update_item};
pub use caterogy_route::{
    create_caterogy, delete_caterogy, get_caterogies, get_caterogy, update_caterogy,
};
pub use product_route::{
    create_product, delete_more_product_by_admin_user, delete_product, get_product,
    get_product_by_user, get_products, get_products_by_user, update_product,
};
pub use product_variant_route::{
    create_product_variant, delete_more_product_variant_by_admin_user, delete_product_variant,
    get_product_variant, get_product_variant_by_user, get_product_variants,
    get_product_variants_by_user, update_product_variant,
};
pub use user_route::{
    create_user, delete_more_user_by_admin, delete_user, get_user, get_users, profile,
    update_profile, update_user,
};

use crate::repository::{
    ActivityLogRepository, AddressRepository, CartRepository, CategoryRepository,
    ProductRepository, ProductVariantRepository, UserRepository,
};

pub const PRODUCT_REPO: ProductRepository = ProductRepository;
pub const USER_REPO: UserRepository = UserRepository;
pub const ADDRESS_REPO: AddressRepository = AddressRepository;
pub const ACTIVITY_REPO: ActivityLogRepository = ActivityLogRepository;
pub const CATEROGY_REPO: CategoryRepository = CategoryRepository;
pub const PRODUCT_VARIANT_REPO: ProductVariantRepository = ProductVariantRepository;
pub const CART_REPO: CartRepository = CartRepository;
