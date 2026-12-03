use crate::{
    enums::{Action, AppError, Model, status::Status},
    interface::{Args, BaseRepository, BaseService},
    internals::ProductInternal,
    models::{NewProduct, UpdateProduct},
    repository::{LOG_REPO, ProductRepository, UserRepository},
    service::{ActivityLogService, activity_log_service::ALogCreateArgs},
};

pub struct ProductService {
    product_repo: ProductRepository,
    log_ser: ActivityLogService,
    user_repo: UserRepository,
}

pub struct ProductCreateArgs {
    pub category_id: i32,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub status: String,
}

pub struct ProductUpdateArgs {
    pub category_id: Option<i32>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<Option<String>>,
    pub brand: Option<Option<String>>,
    pub status: Option<String>,
}

impl BaseService for ProductService {
    type InsertModelInput = ProductCreateArgs;
    type UpdateModelInput = ProductUpdateArgs;
    type AgrsInput = Args;
    type OutputModel = ProductInternal;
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
        let caterogy_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let result = self
            .product_repo
            .find_all(caterogy_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        if result.caterogy.id != caterogy_id {
            return Err(AppError::ValidationError("Caterogy not trust".to_string()));
        }
        if list_model_id.is_empty() {
            return Err(AppError::ValidationError("Dont list emty".to_string()));
        }
        if result.products.len() < list_model_id.len() {
            return Err(AppError::ValidationError("".to_string()));
        }
        let affected_rows = self
            .product_repo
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
                target_type: Some(Model::PRODUCT.as_str().to_string()),
                target_id: Some(target_id_model),
                description: Some("Delete more product by id on Caterogy".to_string()),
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
        let caterogy_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let result = self
            .product_repo
            .find_all(caterogy_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let products = result
            .products
            .into_iter()
            .map(|product| ProductInternal {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at,
                updated_at: product.updated_at,
                deleted_at: product.deleted_at,
            })
            .collect();

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETLIST.as_str().to_string(),
                target_type: Some(Model::PRODUCT.as_str().to_string()),
                target_id: None,
                description: Some("Get list product on caterogy".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(products)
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
        let category_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let product = self
            .product_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound,
                _ => AppError::DatabaseError,
            })?;

        if product.category_id != category_id {
            return Err(AppError::DatabaseError);
        }

        let result = ProductInternal {
            id: product.id,
            category_id: product.category_id,
            name: product.name,
            slug: product.slug,
            description: product.description,
            brand: product.brand,
            status: product.status,
            created_at: product.created_at,
            updated_at: product.updated_at,
            deleted_at: product.deleted_at,
        };

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETONE.as_str().to_string(),
                target_type: Some(Model::PRODUCT.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Get product by id on caterogy".to_string()),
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
        let caterogy_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let target_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let product = self
            .product_repo
            .find_by_id(target_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if product.category_id != caterogy_id {
            return Err(AppError::ValidationError("Caterogy not trust".to_string()));
        }

        let affected_rows = self
            .product_repo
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
                target_type: Some(Model::PRODUCT.as_str().to_string()),
                target_id: Some(target_id.to_string()),
                description: Some("Delete product by id on caterogy".to_string()),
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

        let caterogy_id = args
            .middle_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        self.validate_update(&model_input)?;

        let product = self
            .product_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound,
                _ => AppError::DatabaseError,
            })?;

        if product.category_id != caterogy_id {
            return Err(AppError::ValidationError("Caterogy not trust".to_string()));
        }

        let model = UpdateProduct {
            category_id: model_input.category_id,
            name: model_input.name,
            slug: model_input.slug,
            description: model_input.description,
            brand: model_input.brand,
            status: model_input.status,
        };

        self.product_repo
            .update(model_id, model, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let product = self
            .product_repo
            .find_by_id(model_id, connection)
            .map(|product| ProductInternal {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at,
                updated_at: product.updated_at,
                deleted_at: product.deleted_at,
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
                target_type: Some(Model::PRODUCT.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Update product by id on caterogy".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(product)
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

        let model = NewProduct {
            category_id: model_input.category_id,
            name: model_input.name,
            slug: model_input.slug,
            description: model_input.description,
            brand: model_input.brand,
            status: model_input.status,
        };

        let product = self
            .product_repo
            .create(model, connection)
            .map(|product| ProductInternal {
                id: product.id,
                category_id: product.category_id,
                name: product.name,
                slug: product.slug,
                description: product.description,
                brand: product.brand,
                status: product.status,
                created_at: product.created_at,
                updated_at: product.updated_at,
                deleted_at: product.deleted_at,
            })
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::CREATE.as_str().to_string(),
                target_type: Some(Model::PRODUCT.as_str().to_string()),
                target_id: None,
                description: Some("Create product by id on caterogy".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(product)
    }
}

impl ProductService {
    pub fn new(product_repo: ProductRepository) -> Self {
        Self {
            product_repo,
            log_ser: ActivityLogService::new(LOG_REPO),
            user_repo: UserRepository,
        }
    }

    pub fn validate_name(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Product name is required".to_string(),
            ));
        }

        if value.chars().count() > 255 {
            return Err(AppError::ValidationError(
                "Product name must not exceed 255 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_slug(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Product slug is required".to_string(),
            ));
        }

        if value.len() > 255 {
            return Err(AppError::ValidationError(
                "Product slug must not exceed 255 characters".to_string(),
            ));
        }

        if !value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(AppError::ValidationError(
                "Product slug may only contain lowercase letters, digits and hyphens".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_description(&self, value: &str) -> Result<(), AppError> {
        if value.chars().count() > 5000 {
            return Err(AppError::ValidationError(
                "Product description must not exceed 5000 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_brand(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Product brand must not be empty".to_string(),
            ));
        }

        if value.chars().count() > 255 {
            return Err(AppError::ValidationError(
                "Product brand must not exceed 255 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_category_id(&self, value: i32) -> Result<(), AppError> {
        if value <= 0 {
            return Err(AppError::ValidationError(
                "Category ID must be greater than 0".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_status(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if !["active", "inactive"].contains(&value) {
            return Err(AppError::ValidationError(
                "Product status must be either active or inactive".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_create(&self, data: &ProductCreateArgs) -> Result<(), AppError> {
        self.validate_category_id(data.category_id)?;
        self.validate_name(&data.name)?;
        self.validate_slug(&data.slug)?;

        if let Some(description) = data.description.as_deref() {
            self.validate_description(description)?;
        }

        if let Some(brand) = data.brand.as_deref() {
            self.validate_brand(brand)?;
        }

        self.validate_status(&data.status)?;

        Ok(())
    }

    pub fn validate_update(&self, data: &ProductUpdateArgs) -> Result<(), AppError> {
        if data.category_id.is_none()
            && data.name.is_none()
            && data.slug.is_none()
            && data.description.is_none()
            && data.brand.is_none()
            && data.status.is_none()
        {
            return Err(AppError::ValidationError(
                "At least one field must be provided".to_string(),
            ));
        }

        if let Some(value) = data.category_id {
            self.validate_category_id(value)?;
        }

        if let Some(value) = data.name.as_deref() {
            self.validate_name(value)?;
        }

        if let Some(value) = data.slug.as_deref() {
            self.validate_slug(value)?;
        }

        if let Some(Some(value)) = data.description.as_ref() {
            self.validate_description(value)?;
        }

        if let Some(Some(value)) = data.brand.as_ref() {
            self.validate_brand(value)?;
        }

        if let Some(value) = data.status.as_deref() {
            self.validate_status(value)?;
        }

        Ok(())
    }
}
