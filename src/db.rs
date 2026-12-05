use crate::error::AppError;
use sqlx::{PgPool, migrate, postgres::PgPoolOptions};

pub async fn init_db() -> Result<PgPool, AppError> {
    let url = std::env::var("POSTGRES_URL").expect("POSTGRES_URL must be set");

    let pool = PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_secs(5))
        .max_connections(5)
        .connect(&url)
        .await?;

    migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
