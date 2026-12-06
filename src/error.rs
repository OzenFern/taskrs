use argon2::password_hash;
use axum::response::{IntoResponse, Response};
use axum::{Json, http::StatusCode};
use serde_json::json;
use sqlx::migrate::MigrateError;
use tokio::task;
use tracing::error;

#[derive(Debug)]
pub enum AppError {
    NotFound,
    BadRequest(String),
    Conflict(String),
    Database(sqlx::Error),
    Migrate(MigrateError),
    Argon2PasswordHash(password_hash::Error),
    TokioJoinError(task::JoinError),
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

impl From<password_hash::Error> for AppError {
    fn from(err: password_hash::Error) -> Self {
        match err {
            other => AppError::Argon2PasswordHash(other),
        }
    }
}

impl From<task::JoinError> for AppError {
    fn from(err: task::JoinError) -> Self {
        AppError::TokioJoinError(err)
    }
}

// How to convert AppError into http response
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (code, message) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "Not Found".to_string()),
            Self::BadRequest(m) => (StatusCode::BAD_REQUEST, m.to_string()),
            Self::Conflict(m) => (StatusCode::CONFLICT, m.to_string()),
            Self::Database(e) => {
                error!("Database Error {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
            Self::Migrate(e) => {
                error!("Migration Error {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
            Self::Argon2PasswordHash(e) => {
                error!("Argon2 Password Hashing Error {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
            Self::TokioJoinError(e) => {
                error!("Tokio JoinError {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
        };

        (code, Json(json!({"error": message}))).into_response()
    }
}
