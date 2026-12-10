use diesel::{Connection, ExpressionMethods, MysqlConnection, QueryDsl, RunQueryDsl};

use crate::{
    enums::{Action, AppError, Model, status::Status},
    interface::Args,
    internals::CartViewInternal,
    repository::{CartRepository, LOG_REPO, ProductVariantRepository, UserRepository},
    schema::{cart_items, carts, product_variants},
    service::activity_log_service::{ALogCreateArgs, ActivityLogService},
};

pub struct CartService {
    p_variant_repo: ProductVariantRepository,
    cart_repo: CartRepository,
    user_repo: UserRepository,
    log_ser: ActivityLogService,
}

impl CartService {
    fn actor_work(&self, actor_id: Option<i32>) -> Result<i32, AppError> {
        let actor_id = actor_id.ok_or(AppError::AuthenticationError)?;
        Ok(actor_id)
    }

    pub fn delete_more_cart_items(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<(), AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let user_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let list_model_id = args
            .targets_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let target_id_model: String = format!("{:?}", list_model_id);

        let deleted = self.cart_repo.delete_more(user_id, connection)?;

        if deleted == 0 {
            return Err(AppError::NotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETELIST.as_str().to_string(),
                target_type: Some(Model::CART.as_str().to_string()),
                target_id: Some(target_id_model),
                description: Some("Delete product variant to cart".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    pub fn delete_cart_item(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<(), AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let user_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let deleted = self.cart_repo.delete(connection, user_id, model_id)?;

        if deleted == 0 {
            return Err(AppError::NotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETE.as_str().to_string(),
                target_type: Some(Model::CART.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Delete product variant to cart".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    pub fn update_cart_item(
        &self,
        args: Args,
        quantity: i32,
        connection: &mut MysqlConnection,
    ) -> Result<CartViewInternal, AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        if quantity < 0 {
            return Err(AppError::DatabaseError);
        }

        connection.transaction::<_, AppError, _>(|connection| {
            let (stock, active): (i32, bool) = cart_items::table
                .inner_join(carts::table)
                .inner_join(product_variants::table)
                .filter(cart_items::id.eq(model_id))
                .select((
                    product_variants::stock_quantity,
                    product_variants::is_active,
                ))
                .first(connection)?;

            if !active || quantity > stock {
                return Err(AppError::OutOfStock);
            }

            self.cart_repo
                .update(model_id, quantity, connection)
                .map_err(|_| AppError::DatabaseError)?;

            let _log = self.log_ser.create(
                ALogCreateArgs {
                    actor_id: Some(actor_id),
                    actor_role: Some(role),
                    action: Action::UPDATE.as_str().to_string(),
                    target_type: Some(Model::CART.as_str().to_string()),
                    target_id: Some(model_id.to_string()),
                    description: Some("Update product variant to cart".to_string()),
                    status: Status::SUCCESS.as_str().to_string(),
                    ip_address: None,
                },
                connection,
            );

            self.get_price_and_cart_items(args, connection)
        })
    }

    pub fn add_to_cart(
        &self,
        args: Args,
        quantity: i32,
        connection: &mut MysqlConnection,
    ) -> Result<(), AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let user_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let variant_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        if quantity <= 0 {
            return Err(AppError::ValidationError("".to_string()));
        }
        connection
            .transaction::<_, AppError, _>(|connection| {
                let product_variant = self
                    .p_variant_repo
                    .get_by_variant_id(variant_id, connection)?;

                let (stock, active): (i32, bool) =
                    (product_variant.stock_quantity, product_variant.is_active);

                let cart = self.cart_repo.get_or_create(user_id, connection)?;
                let exiting = self
                    .cart_repo
                    .find_existing_quantity(connection, cart.id, variant_id)?;

                if !active || exiting + quantity > stock {
                    return Err(AppError::OutOfStock);
                }

                let _log = self.log_ser.create(
                    ALogCreateArgs {
                        actor_id: Some(actor_id),
                        actor_role: Some(role),
                        action: Action::ADDTOCART.as_str().to_string(),
                        target_type: Some(Model::CART.as_str().to_string()),
                        target_id: Some(variant_id.to_string()),
                        description: Some("Add product variant to cart".to_string()),
                        status: Status::SUCCESS.as_str().to_string(),
                        ip_address: None,
                    },
                    connection,
                );

                self.cart_repo
                    .upsert_item(connection, cart.id, variant_id, quantity)?;

                Ok(())
            })
            .map_err(|_| AppError::Conflict)
    }

    pub fn get_price_and_cart_items(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<CartViewInternal, AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let user_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let items = self
            .cart_repo
            .get_cart_items(connection, user_id)
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETCARTVIEW.as_str().to_string(),
                target_type: Some(Model::CART.as_str().to_string()),
                target_id: None,
                description: Some("get cart items and price".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        let total = items.iter().map(|i| i.price * i.quantity as i64).sum();
        Ok(CartViewInternal { items, total })
    }

    pub fn new(cart_repo: CartRepository) -> Self {
        Self {
            cart_repo,
            log_ser: ActivityLogService::new(LOG_REPO),
            p_variant_repo: ProductVariantRepository,
            user_repo: UserRepository,
        }
    }
}
