use axum::response::{IntoResponse, Response};
use axum::{Json, http::StatusCode};
use serde_json::json;
use sqlx::migrate::MigrateError;
use tracing::error;

#[derive(Debug)]
pub enum AppError {
    NotFound,
    BadRequest(String),
    Database(sqlx::Error),
    Migrate(MigrateError),
}

// How to convert `?` in sqlx::Error into AppError
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => AppError::NotFound,
            other => AppError::Database(other),
        }
    }
}

impl From<MigrateError> for AppError {
    fn from(err: MigrateError) -> Self {
        match err {
            other => AppError::Migrate(other),
        }
    }
}

// How to convert AppError into http response
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (code, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not Found".to_string()),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m.to_string()),
            AppError::Database(e) => {
                error!("Database Error {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
            AppError::Migrate(e) => {
                error!("Migration Error {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
        };

        (code, Json(json!({"error": message}))).into_response()
    }
}
