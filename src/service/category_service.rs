use diesel::MysqlConnection;

use crate::{
    enums::{Action, AppError, Model, status::Status},
    interface::{Args, BaseRepository, BaseService},
    internals::CategoryInternal,
    models::{NewCategory, UpdateCategory},
    repository::{CategoryRepository, LOG_REPO, UserRepository},
    service::{ActivityLogService, activity_log_service::ALogCreateArgs},
};

pub struct CategoryService {
    category_repo: CategoryRepository,
    log_ser: ActivityLogService,
    user_repo: UserRepository,
}

pub struct CategoryCreateArgs {
    pub parent_id: Option<i32>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

pub struct CategoryUpdateArgs {
    pub parent_id: Option<Option<i32>>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<Option<String>>,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
}

impl BaseService for CategoryService {
    type InsertModelInput = CategoryCreateArgs;
    type UpdateModelInput = CategoryUpdateArgs;
    type AgrsInput = Args;
    type OutputModel = CategoryInternal;
    type OutputError = AppError;

    fn create(
        &self,
        model_input: Self::InsertModelInput,
        args: Self::AgrsInput,
        connection: &mut MysqlConnection,
    ) -> Result<Self::OutputModel, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        self.validate_create(&model_input)?;

        let model = NewCategory {
            parent_id: model_input.parent_id,
            name: model_input.name,
            slug: model_input.slug,
            description: model_input.description,
        };

        let caterogy = self
            .category_repo
            .create(model, connection)
            .map(|caterogy| CategoryInternal {
                id: caterogy.id,
                parent_id: caterogy.parent_id,
                name: caterogy.name,
                slug: caterogy.slug,
                description: caterogy.description,
                sort_order: caterogy.sort_order,
                is_active: caterogy.is_active,
                created_at: caterogy.created_at,
                updated_at: caterogy.updated_at,
            })
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::CREATE.as_str().to_string(),
                target_type: Some(Model::CATEROGY.as_str().to_string()),
                target_id: None,
                description: Some("Create caterogy by id on user admin".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(caterogy)
    }

    fn update(
        &self,
        model_input: Self::UpdateModelInput,
        args: Self::AgrsInput,
        connection: &mut MysqlConnection,
    ) -> Result<Self::OutputModel, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        self.validate_update(&model_input)?;

        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let current_category = self
            .category_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound,
                _ => AppError::DatabaseError,
            })?;

        let model = UpdateCategory {
            parent_id: match model_input.parent_id {
                Some(value) => value,
                None => current_category.parent_id,
            },
            name: model_input.name,
            slug: model_input.slug,
            description: match model_input.description {
                Some(value) => value,
                None => current_category.description.clone(),
            },
            sort_order: model_input.sort_order,
            is_active: model_input.is_active.unwrap_or(current_category.is_active),
        };

        self.category_repo
            .update(model_id, model, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let caterogy = self
            .category_repo
            .find_by_id(model_id, connection)
            .map(|caterogy| CategoryInternal {
                id: caterogy.id,
                parent_id: caterogy.parent_id,
                name: caterogy.name,
                slug: caterogy.slug,
                description: caterogy.description,
                sort_order: caterogy.sort_order,
                is_active: caterogy.is_active,
                created_at: caterogy.created_at,
                updated_at: caterogy.updated_at,
            })
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::UPDATE.as_str().to_string(),
                target_type: Some(Model::CATEROGY.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Update caterogy by id on user admin".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(caterogy)
    }

    fn get_all(
        &self,
        args: Self::AgrsInput,
        connection: &mut MysqlConnection,
    ) -> Result<Vec<Self::OutputModel>, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let caterogies = self
            .category_repo
            .find_all(connection)
            .map_err(|_| AppError::DatabaseError)?;

        let result = caterogies
            .into_iter()
            .map(|caterogy| CategoryInternal {
                id: caterogy.id,
                parent_id: caterogy.parent_id,
                name: caterogy.name,
                slug: caterogy.slug,
                description: caterogy.description,
                sort_order: caterogy.sort_order,
                is_active: caterogy.is_active,
                created_at: caterogy.created_at,
                updated_at: caterogy.updated_at,
            })
            .collect();

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETLIST.as_str().to_string(),
                target_type: Some(Model::CATEROGY.as_str().to_string()),
                target_id: None,
                description: Some("Get list caterogy by user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(result)
    }

    fn get_by_id(
        &self,
        args: Self::AgrsInput,
        connection: &mut MysqlConnection,
    ) -> Result<Self::OutputModel, Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        let caterogy = self
            .category_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::UserNotFound,
                _ => AppError::DatabaseError,
            })?;

        let result = CategoryInternal {
            id: caterogy.id,
            parent_id: caterogy.parent_id,
            name: caterogy.name,
            slug: caterogy.slug,
            description: caterogy.description,
            sort_order: caterogy.sort_order,
            is_active: caterogy.is_active,
            created_at: caterogy.created_at,
            updated_at: caterogy.updated_at,
        };

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETONE.as_str().to_string(),
                target_type: Some(Model::CATEROGY.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Get caterogy by id on user".to_string()),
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
        connection: &mut MysqlConnection,
    ) -> Result<(), Self::OutputError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let affected_rows = self
            .category_repo
            .delete(model_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if affected_rows == 0 {
            return Err(AppError::NotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETE.as_str().to_string(),
                target_type: Some(Model::CATEROGY.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Delete caterogy by id on user admin".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    fn delete_more_model(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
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
        let result = self
            .category_repo
            .find_all(connection)
            .map_err(|_| AppError::DatabaseError)?;
        if list_model_id.is_empty() {
            return Err(AppError::ValidationError("Dont list emty".to_string()));
        }
        if result.len() < list_model_id.len() {
            return Err(AppError::ValidationError("".to_string()));
        }
        let affected_rows = self
            .category_repo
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
                target_type: Some(Model::CATEROGY.as_str().to_string()),
                target_id: Some(target_id_model),
                description: Some("Delete more caterogy by id on user admin".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }
}

impl CategoryService {
    pub fn new(caterogy_repo: CategoryRepository) -> Self {
        Self {
            category_repo: caterogy_repo,
            log_ser: ActivityLogService::new(LOG_REPO),
            user_repo: UserRepository,
        }
    }

    pub fn validate_parent_id(&self, value: Option<i32>) -> Result<(), AppError> {
        if let Some(parent_id) = value {
            if parent_id <= 0 {
                return Err(AppError::ValidationError(
                    "Parent ID must be greater than 0".to_string(),
                ));
            }
        }
        Ok(())
    }

    pub fn validate_name(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Category name is required".to_string(),
            ));
        }

        if value.chars().count() > 255 {
            return Err(AppError::ValidationError(
                "Category name must not exceed 255 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_slug(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Category slug is required".to_string(),
            ));
        }

        if value.len() > 255 {
            return Err(AppError::ValidationError(
                "Category slug must not exceed 255 characters".to_string(),
            ));
        }

        if !value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(AppError::ValidationError(
                "Slug can only contain lowercase letters, numbers and hyphens".to_string(),
            ));
        }

        if value.starts_with('-') || value.ends_with('-') || value.contains("--") {
            return Err(AppError::ValidationError(
                "Slug format is invalid".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_description(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Description cannot be empty".to_string(),
            ));
        }

        if value.chars().count() > 1000 {
            return Err(AppError::ValidationError(
                "Description must not exceed 1000 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_create(&self, data: &CategoryCreateArgs) -> Result<(), AppError> {
        self.validate_parent_id(data.parent_id)?;
        self.validate_name(&data.name)?;
        self.validate_slug(&data.slug)?;

        if let Some(description) = data.description.as_deref() {
            self.validate_description(description)?;
        }

        Ok(())
    }

    pub fn validate_update(&self, data: &CategoryUpdateArgs) -> Result<(), AppError> {
        if data.parent_id.is_none()
            && data.name.is_none()
            && data.slug.is_none()
            && data.description.is_none()
            && data.sort_order.is_none()
            && data.is_active.is_none()
        {
            return Err(AppError::ValidationError(
                "At least one field must be provided".to_string(),
            ));
        }

        if let Some(Some(parent_id)) = data.parent_id {
            self.validate_parent_id(Some(parent_id))?;
        }

        if let Some(name) = data.name.as_deref() {
            self.validate_name(name)?;
        }

        if let Some(slug) = data.slug.as_deref() {
            self.validate_slug(slug)?;
        }

        if let Some(description) = &data.description {
            if let Some(description) = description {
                self.validate_description(description)?;
            }
        }

        if let Some(sort_order) = data.sort_order {
            if sort_order < 0 {
                return Err(AppError::ValidationError(
                    "Sort order must not be negative".to_string(),
                ));
            }
        }

        if let Some(is_active) = data.is_active {
            let _ = is_active;
        }

        Ok(())
    }
}
