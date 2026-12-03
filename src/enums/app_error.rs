use rocket::http::Status;

#[derive(Debug)]
pub enum AppError {
    UserAlreadyExists,
    UserNotFound,
    ValidationError(String),
    AuthenticationError,
    DatabaseError,
    PasswordHashError,
    Forbidden,
    InvalidRole,
    NotFound,
}

impl AppError {
    pub fn status(&self) -> Status {
        match self {
            AppError::UserNotFound => Status::NotFound,
            AppError::UserAlreadyExists => Status::Conflict,
            AppError::ValidationError(_error) => Status::BadRequest,
            AppError::AuthenticationError => Status::Unauthorized,
            AppError::DatabaseError => Status::InternalServerError,
            AppError::PasswordHashError => Status::InternalServerError,
            AppError::Forbidden => Status::Forbidden,
            AppError::InvalidRole => Status::BadRequest,
            AppError::NotFound => Status::NotFound,
        }
    }
}
