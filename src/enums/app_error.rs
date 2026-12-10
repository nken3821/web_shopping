use rocket::http::Status;

#[derive(Debug)]
#[allow(dead_code)] // go bo khi du an hoan thien
pub enum AppError {
    // User
    UserAlreadyExists,
    UserNotFound,

    // Validation
    ValidationError(String),

    // Authentication & Authorization
    AuthenticationError,
    Forbidden,
    InvalidRole,

    // Database
    DatabaseError,
    PasswordHashError,

    // General
    NotFound,
    Conflict,

    // Product / Inventory
    OutOfStock,

    // Cart
    CartNotFound,
    InvalidCartQuantity,
}

impl AppError {
    pub fn status(&self) -> Status {
        match self {
            Self::UserNotFound | Self::NotFound | Self::CartNotFound => Status::NotFound,

            Self::UserAlreadyExists | Self::Conflict | Self::OutOfStock => Status::Conflict,

            Self::ValidationError(_) | Self::InvalidRole | Self::InvalidCartQuantity => {
                Status::BadRequest
            }

            Self::AuthenticationError => Status::Unauthorized,

            Self::Forbidden => Status::Forbidden,

            Self::DatabaseError | Self::PasswordHashError => Status::InternalServerError,
        }
    }
}

impl From<diesel::result::Error> for AppError {
    fn from(error: diesel::result::Error) -> Self {
        match error {
            diesel::result::Error::NotFound => Self::NotFound,
            _ => Self::DatabaseError,
        }
    }
}
