use axum::response::{IntoResponse, Response};
use axum::{Json, http::StatusCode};
use serde_json::json;

pub enum AppError {
    NotFound,
    BadRequest(String),
    Database(sqlx::Error),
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

// How to convert AppError into http response
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (code, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not Found".to_string()),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m.to_string()),
            AppError::Database(e) => {
                eprintln!("Database Error {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
        };

        (code, Json(json!({"error": message}))).into_response()
    }
}
