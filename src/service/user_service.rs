use bcrypt::{DEFAULT_COST, hash};
use diesel::MysqlConnection;
use validator::ValidateEmail;

use crate::enums::status::Status;
use crate::enums::{Action, AppError, Model};
use crate::interface::Args;
use crate::interface::{BaseRepository, BaseService};
use crate::internals::UserInternal;
use crate::models::{NewUser, UpdateUser};
use crate::repository::{LOG_REPO, UserRepository};
use crate::service::activity_log_service::{ALogCreateArgs, ActivityLogService};

pub struct UserService {
    user_repo: UserRepository,
    log_ser: ActivityLogService,
}

pub struct UserCreateArgs {
    pub email: String,
    pub fullname: String,
    pub password: String,
    pub phone: String,
}

pub struct UserUpdateArgs {
    pub fullname: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

impl BaseService for UserService {
    type InsertModelInput = UserCreateArgs;
    type UpdateModelInput = UserUpdateArgs;
    type AgrsInput = Args;
    type OutputModel = UserInternal;
    type OutputError = AppError;

    fn delete_more_model(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<(), AppError> {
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
            .user_repo
            .find_all(connection)
            .map_err(|_| AppError::DatabaseError)?;

        if list_model_id.is_empty() {
            return Err(AppError::ValidationError("Dont list emty".to_string()));
        }
        if result.len() <= list_model_id.len() {
            return Err(AppError::ValidationError("".to_string()));
        }

        let affected_rows = self
            .user_repo
            .delete_more(list_model_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if affected_rows == 0 {
            return Err(AppError::UserNotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETE.as_str().to_string(),
                target_type: Some(Model::USER.as_str().to_string()),
                target_id: Some(target_id_model),
                description: Some("Delete more address by id on user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    fn get_all(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<Vec<UserInternal>, AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let users = self
            .user_repo
            .find_all(connection)
            .map_err(|_| AppError::DatabaseError)?;
        let result = users
            .into_iter()
            .map(|user| UserInternal {
                id: user.id,
                email: user.email,
                full_name: user.full_name,
                user_name: user.user_name,
                phone: user.phone,
                role: user.role,
                created_at: user.created_at,
                updated_at: user.updated_at,
            })
            .collect();

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETLIST.as_str().to_string(),
                target_type: Some(Model::ADDRESS.as_str().to_string()),
                target_id: None,
                description: Some("Get list address on user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(result)
    }

    fn get_by_id(
        &self,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<UserInternal, AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let user =
            self.user_repo
                .find_by_id(model_id, connection)
                .map_err(|error| match error {
                    diesel::result::Error::NotFound => AppError::UserNotFound,
                    _ => AppError::DatabaseError,
                })?;
        let result = UserInternal {
            id: user.id,
            email: user.email,
            full_name: user.full_name,
            user_name: user.user_name,
            phone: user.phone,
            role: user.role,
            created_at: user.created_at,
            updated_at: user.updated_at,
        };

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::GETONE.as_str().to_string(),
                target_type: Some(Model::USER.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Get address by id on user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(result)
    }

    fn delete(&self, args: Args, connection: &mut MysqlConnection) -> Result<(), AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;
        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;
        let affected_rows = self
            .user_repo
            .delete(model_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        if affected_rows == 0 {
            return Err(AppError::UserNotFound);
        }

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::DELETE.as_str().to_string(),
                target_type: Some(Model::USER.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Delete address by id on user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(())
    }

    fn update(
        &self,
        model_input: UserUpdateArgs,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<UserInternal, AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        self.validate_update(&model_input)?;

        let model_id = args
            .target_id
            .ok_or(AppError::ValidationError("".to_string()))?;

        self.user_repo
            .find_by_id(model_id, connection)
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::UserNotFound,
                _ => AppError::DatabaseError,
            })?;

        let model = UpdateUser {
            full_name: model_input.fullname,
            phone: model_input.phone,
            email: model_input.email,
        };

        self.user_repo
            .update(model_id, model, connection)
            .map_err(|_| AppError::DatabaseError)?;

        let user = self
            .user_repo
            .find_by_id(model_id, connection)
            .map(|user| UserInternal {
                id: user.id,
                email: user.email,
                full_name: user.full_name,
                user_name: user.user_name,
                phone: user.phone,
                role: user.role,
                created_at: user.created_at,
                updated_at: user.updated_at,
            })
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::UPDATE.as_str().to_string(),
                target_type: Some(Model::USER.as_str().to_string()),
                target_id: Some(model_id.to_string()),
                description: Some("Update address by id on user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(user)
    }

    fn create(
        &self,
        model_input: UserCreateArgs,
        args: Args,
        connection: &mut MysqlConnection,
    ) -> Result<UserInternal, AppError> {
        let actor_id = self.actor_work(args.actor_id)?;
        let role = self
            .user_repo
            .get_role(actor_id, connection)
            .map_err(|_| AppError::DatabaseError)?;

        self.validate_create(&model_input)?;

        match self.user_repo.find_by_email(&model_input.email, connection) {
            Ok(_) => return Err(AppError::UserAlreadyExists),
            Err(diesel::result::Error::NotFound) => {}
            Err(_) => return Err(AppError::DatabaseError),
        }

        let username = self.get_email_prefix(&model_input.email);

        let password_hash =
            hash(model_input.password, DEFAULT_COST).map_err(|_| AppError::PasswordHashError)?;

        let model = NewUser {
            user_name: username,
            email: model_input.email,
            password_hash,
            phone: model_input.phone,
            full_name: model_input.fullname,
        };

        let user = self
            .user_repo
            .create(model, connection)
            .map(|user| UserInternal {
                id: user.id,
                email: user.email,
                full_name: user.full_name,
                user_name: user.user_name,
                phone: user.phone,
                role: user.role,
                created_at: user.created_at,
                updated_at: user.updated_at,
            })
            .map_err(|_| AppError::DatabaseError)?;

        let _log = self.log_ser.create(
            ALogCreateArgs {
                actor_id: Some(actor_id),
                actor_role: Some(role),
                action: Action::CREATE.as_str().to_string(),
                target_type: Some(Model::USER.as_str().to_string()),
                target_id: None,
                description: Some("Create address by id on user".to_string()),
                status: Status::SUCCESS.as_str().to_string(),
                ip_address: None,
            },
            connection,
        );

        Ok(user)
    }
}

impl UserService {
    pub fn new(user_repo: UserRepository) -> Self {
        Self {
            user_repo,
            log_ser: ActivityLogService::new(LOG_REPO),
        }
    }

    fn get_email_prefix(&self, email: &str) -> String {
        email
            .split_once('@')
            .map(|(prefix, _)| prefix.to_string())
            .unwrap_or_default()
    }

    pub fn validate_email(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() || value.chars().any(char::is_whitespace) {
            return Err(AppError::ValidationError(
                "Email cannot be empty or contain whitespace".to_string(),
            ));
        }

        if !value.validate_email() {
            return Err(AppError::ValidationError(
                "Email format is invalid".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_phone(&self, value: &str) -> Result<(), AppError> {
        if value.trim().is_empty()
            || value.chars().any(char::is_whitespace)
            || value.len() != 10
            || !value.starts_with('0')
            || !value.chars().all(|c| c.is_ascii_digit())
        {
            return Err(AppError::ValidationError(
                "Phone must contain exactly 10 digits and start with 0".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_fullname(&self, value: &str) -> Result<(), AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(AppError::ValidationError(
                "Full name is required".to_string(),
            ));
        }

        if value.chars().count() > 255 {
            return Err(AppError::ValidationError(
                "Full name must not exceed 255 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_password(&self, value: &str) -> Result<(), AppError> {
        if value.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Password is required".to_string(),
            ));
        }

        if value.len() < 6 {
            return Err(AppError::ValidationError(
                "Password must contain at least 6 characters".to_string(),
            ));
        }

        Ok(())
    }

    pub fn validate_create(&self, data: &UserCreateArgs) -> Result<(), AppError> {
        self.validate_email(&data.email)?;
        self.validate_phone(&data.phone)?;
        self.validate_fullname(&data.fullname)?;
        self.validate_password(&data.password)?;

        Ok(())
    }

    pub fn validate_update(&self, data: &UserUpdateArgs) -> Result<(), AppError> {
        if data.email.is_none() && data.fullname.is_none() && data.phone.is_none() {
            return Err(AppError::ValidationError(
                "At least one field must be provided".to_string(),
            ));
        }

        if let Some(email) = data.email.as_deref() {
            self.validate_email(email)?;
        }

        if let Some(phone) = data.phone.as_deref() {
            self.validate_phone(phone)?;
        }

        if let Some(fullname) = data.fullname.as_deref() {
            self.validate_fullname(fullname)?;
        }

        Ok(())
    }
}
