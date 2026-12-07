use crate::auth::password::{hash_password, verify_password};
use crate::auth::session::create_session;
use crate::error::AppError;
use crate::models::auth::{RegisterRequest, User, UserCredentials};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use sqlx::query_as;
use tokio::task::spawn_blocking;
use tower_sessions::Session;
use tracing::instrument;

#[instrument]
fn check_req_payload(payload: &RegisterRequest) -> Result<String, AppError> {
    let email = &payload.email.trim().to_ascii_lowercase();

    if !email.contains('@')
        || email.len() > 254
        || payload.password.len() < 12
        || payload.password.len() > 1024
    {
        return Err(AppError::BadRequest("Invalid email address".into()));
    }
    Ok(email.to_string())
}

#[instrument(skip(session, state))]
pub async fn register(
    session: Session,
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let email = check_req_payload(&payload)?;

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

    create_session(&session, user.id).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

#[instrument(skip(session, state))]
pub async fn login(
    session: Session,
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let email = check_req_payload(&payload)?;

    let credentials = query_as::<_, UserCredentials>(
        r#"
            SELECT id, email, password_hash
            FROM users
            WHERE email = $1"#,
    )
    .bind(email)
    .fetch_optional(&state.db)
    .await?;

    let (id, email, password_hash) = match credentials {
        Some(credentials) => (credentials.id, credentials.email, credentials.password_hash),
        None => return Err(AppError::NotFound),
    };

    let valid_password =
        spawn_blocking(move || verify_password(&payload.password, &password_hash)).await??;

    if valid_password {
        create_session(&session, id).await?;
        Ok((StatusCode::OK, Json(User { id, email })))
    } else {
        Err(AppError::BadRequest("Invalid email or password".into()))
    }
}
