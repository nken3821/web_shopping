use crate::models::cart::CartItemView;
use crate::{
    models::cart::Cart,
    schema::{cart_items, carts, product_variants, products},
};
use diesel::OptionalExtension;
use diesel::sql_types::Integer;
use diesel::{ExpressionMethods, MysqlConnection, QueryDsl, QueryResult, RunQueryDsl};

pub struct CartRepository;

impl CartRepository {
    pub fn get_or_create(
        &self,
        user_id: i32,
        connection: &mut MysqlConnection,
    ) -> QueryResult<Cart> {
        diesel::insert_or_ignore_into(carts::table)
            .values(carts::user_id.eq(user_id))
            .execute(connection)?;

        carts::table
            .filter(carts::user_id.eq(user_id))
            .first(connection)
    }

    pub fn find_existing_quantity(
        &self,
        connection: &mut MysqlConnection,
        cart_id: i32,
        variant_id: i32,
    ) -> QueryResult<i32> {
        Ok(cart_items::table
            .filter(cart_items::cart_id.eq(cart_id))
            .filter(cart_items::variant_id.eq(variant_id))
            .select(cart_items::quantity)
            .first(connection)
            .optional()?
            .unwrap_or(0))
    }

    pub fn upsert_item(
        &self,
        connection: &mut MysqlConnection,
        cart_id: i32,
        variant_id: i32,
        quantity: i32,
    ) -> QueryResult<usize> {
        diesel::sql_query(
            "INSERT INTO cart_items (cart_id, variant_id, quantity) VALUES (?, ?, ?)
             ON DUPLICATE KEY UPDATE quantity = quantity + VALUES(quantity)",
        )
        .bind::<Integer, _>(cart_id)
        .bind::<Integer, _>(variant_id)
        .bind::<Integer, _>(quantity)
        .execute(connection)
    }

    pub fn get_cart_items(
        &self,
        connection: &mut MysqlConnection,
        user_id: i32,
    ) -> QueryResult<Vec<CartItemView>> {
        let cart = self.get_or_create(user_id, connection)?;

        let items: Vec<CartItemView> = cart_items::table
            .inner_join(product_variants::table.inner_join(products::table))
            .filter(cart_items::cart_id.eq(cart.id))
            .select((
                cart_items::id,
                product_variants::id,
                products::name,
                product_variants::name,
                product_variants::price,
                cart_items::quantity,
                product_variants::stock_quantity,
            ))
            .load(connection)?;

        Ok(items)
    }

    pub fn update(
        &self,
        item_id: i32,
        quantity: i32,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::update(cart_items::table.find(item_id))
            .set(cart_items::quantity.eq(quantity))
            .execute(connection)
    }

    pub fn delete(
        &self,
        connection: &mut MysqlConnection,
        user_id: i32,
        item_id: i32,
    ) -> QueryResult<usize> {
        let deleted = diesel::delete(
            cart_items::table.filter(cart_items::id.eq(item_id)).filter(
                cart_items::cart_id.eq_any(
                    carts::table
                        .filter(carts::user_id.eq(user_id))
                        .select(carts::id),
                ),
            ),
        )
        .execute(connection)?;

        Ok(deleted)
    }

    pub fn delete_more(
        &self,
        user_id: i32,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::delete(
            cart_items::table.filter(
                cart_items::cart_id.eq_any(
                    carts::table
                        .filter(carts::user_id.eq(user_id))
                        .select(carts::id),
                ),
            ),
        )
        .execute(connection)
    }
}
