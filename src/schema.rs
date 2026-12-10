// @generated automatically by Diesel CLI.

diesel::table! {
    activity_logs (id) {
        id -> Integer,
        actor_id -> Nullable<Integer>,
        #[max_length = 20]
        actor_role -> Nullable<Varchar>,
        #[max_length = 100]
        action -> Varchar,
        #[max_length = 50]
        target_type -> Nullable<Varchar>,
        #[max_length = 100]
        target_id -> Nullable<Varchar>,
        #[max_length = 255]
        description -> Nullable<Varchar>,
        #[max_length = 20]
        status -> Varchar,
        #[max_length = 45]
        ip_address -> Nullable<Varchar>,
        created_at -> Datetime,
    }
}

diesel::table! {
    addresses (id) {
        id -> Integer,
        user_id -> Integer,
        #[max_length = 100]
        receiver_name -> Varchar,
        #[max_length = 10]
        phone -> Varchar,
        #[max_length = 100]
        province -> Varchar,
        #[max_length = 100]
        district -> Nullable<Varchar>,
        #[max_length = 100]
        ward -> Varchar,
        #[max_length = 255]
        street -> Varchar,
        is_default -> Bool,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}

diesel::table! {
    cart_items (id) {
        id -> Integer,
        cart_id -> Integer,
        variant_id -> Integer,
        quantity -> Integer,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}

diesel::table! {
    carts (id) {
        id -> Integer,
        user_id -> Integer,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}

diesel::table! {
    categories (id) {
        id -> Integer,
        parent_id -> Nullable<Integer>,
        #[max_length = 100]
        name -> Varchar,
        #[max_length = 120]
        slug -> Varchar,
        #[max_length = 500]
        description -> Nullable<Varchar>,
        sort_order -> Integer,
        is_active -> Bool,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}

diesel::table! {
    product_images (id) {
        id -> Integer,
        product_id -> Integer,
        variant_id -> Nullable<Integer>,
        #[max_length = 500]
        url -> Varchar,
        #[max_length = 255]
        alt_text -> Nullable<Varchar>,
        sort_order -> Integer,
        created_at -> Datetime,
    }
}

diesel::table! {
    product_variants (id) {
        id -> Integer,
        product_id -> Integer,
        #[max_length = 64]
        sku -> Varchar,
        #[max_length = 150]
        name -> Nullable<Varchar>,
        price -> Bigint,
        compare_at_price -> Nullable<Bigint>,
        stock_quantity -> Integer,
        attributes -> Nullable<Json>,
        is_active -> Bool,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}

diesel::table! {
    products (id) {
        id -> Integer,
        category_id -> Integer,
        #[max_length = 255]
        name -> Varchar,
        #[max_length = 280]
        slug -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 100]
        brand -> Nullable<Varchar>,
        #[max_length = 20]
        status -> Varchar,
        created_at -> Datetime,
        updated_at -> Datetime,
        deleted_at -> Nullable<Datetime>,
    }
}

diesel::table! {
    users (id) {
        id -> Integer,
        #[max_length = 100]
        email -> Varchar,
        #[max_length = 100]
        password_hash -> Varchar,
        #[max_length = 100]
        full_name -> Varchar,
        #[max_length = 50]
        user_name -> Varchar,
        #[max_length = 10]
        phone -> Varchar,
        created_at -> Datetime,
        updated_at -> Datetime,
        #[max_length = 50]
        role -> Varchar,
    }
}

diesel::joinable!(addresses -> users (user_id));
diesel::joinable!(cart_items -> carts (cart_id));
diesel::joinable!(cart_items -> product_variants (variant_id));
diesel::joinable!(carts -> users (user_id));
diesel::joinable!(product_images -> product_variants (variant_id));
diesel::joinable!(product_images -> products (product_id));
diesel::joinable!(product_variants -> products (product_id));
diesel::joinable!(products -> categories (category_id));

diesel::allow_tables_to_appear_in_same_query!(
    activity_logs,
    addresses,
    cart_items,
    carts,
    categories,
    product_images,
    product_variants,
    products,
    users,
);
