use crate::error::AppError;
use tower_sessions::Session;
use tracing::instrument;
use uuid::Uuid;

#[instrument(skip(session))]
pub async fn create_session(session: &Session, user_id: Uuid) -> Result<(), AppError> {
    session.cycle_id().await?;

    session.insert("user_id", user_id).await?;

    Ok(())
}
