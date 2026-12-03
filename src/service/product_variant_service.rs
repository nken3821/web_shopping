use crate::{
    enums::{Action, AppError, Model, status::Status},
    interface::{Args, BaseRepository, BaseService},
    internals::ProductVariantInternal,
    models::{NewProductVariant, UpdateProductVariant},
    repository::{LOG_REPO, ProductVariantRepository, UserRepository},
    service::{ActivityLogService, activity_log_service::ALogCreateArgs},
};

pub struct ProductVariantService {
    product_variant_repo: ProductVariantRepository,
    log_ser: ActivityLogService,
    user_repo: UserRepository,
}

pub struct ProductVariantCreateArgs {
    pub product_id: i32,
    pub sku: String,
    pub name: Option<String>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub stock_quantity: i32,
    pub attributes: Option<serde_json::Value>,
}

pub struct ProductVariantUpdateArgs {
    pub product_id: Option<i32>,
    pub sku: Option<String>,
    pub name: Option<Option<String>>,
    pub price: Option<i64>,
    pub compare_at_price: Option<Option<i64>>,
    pub stock_quantity: Option<i32>,
    pub attributes: Option<Option<serde_json::Value>>,
    pub is_active: Option<bool>,
}

impl BaseService for ProductVariantService {
    type InsertModelInput = ProductVariantCreateArgs;
    type UpdateModelInput = ProductVariantUpdateArgs;
    type AgrsInput = Args;
    type OutputModel = ProductVariantInternal;
    type OutputError = AppError;

    fn delete_more_model(
        &self,
        args: Args,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> Result<(), Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let list_model_id = args
            .targets_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let target_id_model: String = format!("{:?}", list_model_id);
        let product_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let result = self
            .product_variant_repo
            .find_all(product_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if result.product.id != product_id {
            return Err(AppError::ValidationError("Product not trust".to_string()));
        }
        if list_model_id.is_empty() {
            return Err(AppError::ValidationError("Dont list emty".to_string()));
        }
        if result.product_variants.len() < list_model_id.len() {
            return Err(AppError::ValidationError("".to_string()));
        }

        let affected_rows = self
            .product_variant_repo
            .delete_more(list_model_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if affected_rows == 0 {
            return Err(AppError::NotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETE.as_str().to_string(),
                target_type: Some(Model::PRODUCTVARIANT.as_str().to_string()),
                target_id: Some(target_id_model),
                description: Some("Delete more product variant by id on Caterogy".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    fn get_all(
        &self,
        args: Self::AgrsInput,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> Result<Vec<Self::OutputModel>, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let product_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let result = self
            .product_variant_repo
            .find_all(product_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let product_variants = result
            .product_variants
            .into_iter()
            .map(|product_variant| ProductVariantInternal {
                id: product_variant.product_id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at,
                updated_at: product_variant.updated_at,
            })
            .collect();

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETLIST.as_str().to_string(),
                target_type: Some(Model::PRODUCTVARIANT.as_str().to_string()),
                target_id: None,
                description: Some("Get list product variant on product".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(product_variants)
    }

    fn get_by_id(
        &self,
        args: Self::AgrsInput,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> Result<Self::OutputModel, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let product_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let product_variant = self
            .product_variant_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound,
                _ => AppError::DatabaseError,
            })?;

        if product_variant.product_id != product_id {
            return Err(AppError::DatabaseError);
        }

        let result = ProductVariantInternal {
            id: product_variant.product_id,
            product_id: product_variant.product_id,
            sku: product_variant.sku,
            name: product_variant.name,
            price: product_variant.price,
            compare_at_price: product_variant.compare_at_price,
            stock_quantity: product_variant.stock_quantity,
            attributes: product_variant.attributes,
            is_active: product_variant.is_active,
            created_at: product_variant.created_at,
            updated_at: product_variant.updated_at,
        };

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETONE.as_str().to_string(),
                target_type: Some(Model::PRODUCTVARIANT.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Get product variant by id on product".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(result)
    }

    fn delete(
        &self,
        args: Self::AgrsInput,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> Result<(), Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let product_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let target_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let product_variant = self
            .product_variant_repo
            .find_by_id(target_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if product_variant.product_id != product_id {
            return Err(AppError::ValidationError("Product not trust".to_string()));
        }

        let affected_rows = self
            .product_variant_repo
            .delete(target_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if affected_rows == 0 {
            return Err(AppError::NotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETE.as_str().to_string(),
                target_type: Some(Model::PRODUCTVARIANT.as_str().to_string()),
                target_id: Some(target_id.to_string()),
                description: Some("Delete product variant by id on product".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    fn update(
        &self,
        model_input: Self::UpdateModelInput,
        args: Self::AgrsInput,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> Result<Self::OutputModel, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let product_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        self.validate_update(&model_input)?;

        let product_variant = self
            .product_variant_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound,
                _ => AppError::DatabaseError,
            })?;

        if product_variant.product_id != product_id {
            return Err(AppError::ValidationError("Product not trust".to_string()));
        }

        let model = UpdateProductVariant {
            product_id: model_input.product_id,
            sku: model_input.sku,
            name: model_input.name,
            price: model_input.price,
            compare_at_price: model_input.compare_at_price,
            stock_quantity: model_input.stock_quantity,
            attributes: model_input.attributes,
            is_active: model_input.is_active,
        };

        self.product_variant_repo
            .update(model_id, model, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let product_variant = self
            .product_variant_repo
            .find_by_id(model_id, connection)
            .map(|product_variant| ProductVariantInternal {
                id: product_variant.product_id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at,
                updated_at: product_variant.updated_at,
            })
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound,
                _ => AppError::DatabaseError,
            })?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::UPDATE.as_str().to_string(),
                target_type: Some(Model::PRODUCTVARIANT.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Update product variant by id on product".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(product_variant)
    }

    fn create(
        &self,
        model_input: Self::InsertModelInput,
        args: Self::AgrsInput,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> Result<Self::OutputModel, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        self.validate_create(&model_input)?;

        let model = NewProductVariant {
            product_id: model_input.product_id,
            sku: model_input.sku,
            name: model_input.name,
            price: model_input.price,
            compare_at_price: model_input.compare_at_price,
            stock_quantity: model_input.stock_quantity,
            attributes: model_input.attributes,
        };

        let product_variant = self
            .product_variant_repo
            .create(model, connection)
            .map(|product_variant| ProductVariantInternal {
                id: product_variant.product_id,
                product_id: product_variant.product_id,
                sku: product_variant.sku,
                name: product_variant.name,
                price: product_variant.price,
                compare_at_price: product_variant.compare_at_price,
                stock_quantity: product_variant.stock_quantity,
                attributes: product_variant.attributes,
                is_active: product_variant.is_active,
                created_at: product_variant.created_at,
                updated_at: product_variant.updated_at,
            })
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::CREATE.as_str().to_string(),
                target_type: Some(Model::PRODUCTVARIANT.as_str().to_string()),
                target_id: None,
                description: Some("Create product variant by id on product".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(product_variant)
    }
}

impl ProductVariantService {
    pub fn new(product_variant_repo: ProductVariantRepository) -> Self {
        Self {
            product_variant_repo,
            log_ser: ActivityLogService::new(LOG_REPO),
            user_repo: UserRepository,
        }
    }

    pub fn validate_product_id(&self, value: i32) -> Result<(), AppError> {
        if value <= 0 {
            return Err(AppError::ValidationError(
                "Product ID must be greater than 0".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_sku(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError("SKU is required".to_string()));
        }

        if value.chars().count() > 100 {
            return Err(AppError::ValidationError(
                "SKU must not exceed 100 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_name(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Variant name must not be empty".to_string(),
            ));
        }

        if value.chars().count() > 255 {
            return Err(AppError::ValidationError(
                "Variant name must not exceed 255 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_price(&self, value: i64) -> Result<(), AppError> {
        if value < 0 {
            return Err(AppError::ValidationError(
                "Price must be greater than or equal to 0".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_compare_at_price(&self, value: i64) -> Result<(), AppError> {
        if value < 0 {
            return Err(AppError::ValidationError(
                "Compare at price must be greater than or equal to 0".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_stock_quantity(&self, value: i32) -> Result<(), AppError> {
        if value < 0 {
            return Err(AppError::ValidationError(
                "Stock quantity must be greater than or equal to 0".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_attributes(&self, value: &serde_json::Value) -> Result<(), AppError> {
        if !value.is_object() {
            return Err(AppError::ValidationError(
                "Attributes must be a valid JSON object".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_create(&self, data: &ProductVariantCreateArgs) -> Result<(), AppError> {
        self.validate_product_id(data.product_id)?;
        self.validate_sku(&data.sku)?;
        self.validate_price(data.price)?;
        self.validate_stock_quantity(data.stock_quantity)?;

        if let Some(name) = data.name.as_deref() {
            self.validate_name(name)?;
        }

        if let Some(compare_at_price) = data.compare_at_price {
            self.validate_compare_at_price(compare_at_price)?;
        }

        if let Some(attributes) = data.attributes.as_ref() {
            self.validate_attributes(attributes)?;
        }

        Ok(())
    }

    pub fn validate_update(&self, data: &ProductVariantUpdateArgs) -> Result<(), AppError> {
        if data.product_id.is_none()
            && data.sku.is_none()
            && data.name.is_none()
            && data.price.is_none()
            && data.compare_at_price.is_none()
            && data.stock_quantity.is_none()
            && data.attributes.is_none()
            && data.is_active.is_none()
        {
            return Err(AppError::ValidationError(
                "At least one field must be provided".to_string(),
            ));
        }

        if let Some(value) = data.product_id {
            self.validate_product_id(value)?;
        }

        if let Some(value) = data.sku.as_deref() {
            self.validate_sku(value)?;
        }

        if let Some(Some(value)) = data.name.as_ref() {
            self.validate_name(value)?;
        }

        if let Some(value) = data.price {
            self.validate_price(value)?;
        }

        if let Some(Some(value)) = data.compare_at_price {
            self.validate_compare_at_price(value)?;
        }

        if let Some(value) = data.stock_quantity {
            self.validate_stock_quantity(value)?;
        }

        if let Some(Some(value)) = data.attributes.as_ref() {
            self.validate_attributes(value)?;
        }

        Ok(())
    }
}
