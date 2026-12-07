use sqlx::PgPool;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use tower_sessions_sqlx_store::PostgresStore;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: PgPool,
    pub session_store: PostgresStore,
}

#[derive(Debug, Clone)]
pub struct ApiMetrics {
    pub total_requests: Arc<AtomicUsize>,
    pub successful_responses: Arc<AtomicUsize>,
    pub failed_responses: Arc<AtomicUsize>,
}

impl ApiMetrics {
    pub fn new() -> Self {
        Self {
            total_requests: Arc::new(Default::default()),
            successful_responses: Arc::new(Default::default()),
            failed_responses: Arc::new(Default::default()),
        }
    }
}
