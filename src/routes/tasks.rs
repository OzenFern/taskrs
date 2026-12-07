use crate::handlers::tasks::{create_task, delete_task, get_task, list_tasks, update_task};
use crate::middlewares::auth::require_auth;
use crate::state::AppState;
use axum::{Router, middleware, routing::get};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tasks).post(create_task))
        .route(
            "/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .route_layer(middleware::from_fn(require_auth))
}
