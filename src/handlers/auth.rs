use crate::auth::password::hash_password;
use crate::error::AppError;
use crate::models::auth::{RegisterRequest, User};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use sqlx::query_as;
use tokio::task::spawn_blocking;
use tracing::instrument;

#[instrument(skip_all)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let email = payload.email.trim().to_ascii_lowercase();

    if !email.contains('@')
        || email.len() > 254
        || payload.password.len() < 12
        || payload.password.len() > 1024
    {
        return Err(AppError::BadRequest("Invalid email address".into()));
    }

    let password_hash = spawn_blocking(move || hash_password(&payload.password)).await??;

    let user = query_as::<_, User>(
        r#"
                                   INSERT INTO users (email, password_hash)
                                   VALUES ($1, $2)
                                   ON CONFLICT DO NOTHING
                                   RETURNING id, email
                                   "#,
    )
    .bind(email)
    .bind(password_hash)
    .fetch_optional(&state.db)
    .await?;

    let Some(user) = user else {
        return Err(AppError::Conflict("Email already registered".into()));
    };

    Ok((StatusCode::CREATED, Json(user)))
}
