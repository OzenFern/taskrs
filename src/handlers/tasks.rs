use crate::models::task::{CreateTask, Page, QueryTask, Task, UpdateTask};
use crate::state::AppState;
use axum::extract::{Json, Path, Query, State};
use axum::http::StatusCode;
use std::sync::atomic::Ordering;

pub async fn list_tasks(
    State(state): State<AppState>,
    Query(params): Query<QueryTask>,
) -> Json<Page> {
    let tasks = state.tasks.lock().unwrap();

    let limit = params.limit.unwrap_or(50).clamp(1, 100);
    let current_page = params.page.unwrap_or(1).max(1);
    let offset = current_page.saturating_sub(1) * limit;

    let filtered: Vec<&Task> = tasks
        .iter()
        .filter(|task| params.done.is_none_or(|d| task.done == d))
        .collect();

    let total_pages = filtered.len().div_ceil(limit);

    let items: Vec<Task> = filtered
        .into_iter()
        .skip(offset)
        .take(limit)
        .cloned()
        .collect();

    Json(Page {
        total_pages,
        limit,
        current_page,
        items,
    })
}

pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> (StatusCode, Json<Task>) {
    let next_id = state.next_id.fetch_add(1, Ordering::Relaxed);

    let task = Task {
        id: next_id,
        name: payload.name,
        done: false,
    };

    state.tasks.lock().unwrap().push(task.clone());

    (StatusCode::CREATED, Json(task))
}
pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Task>, StatusCode> {
    let tasks = state.tasks.lock().unwrap();

    tasks
        .iter()
        .find(|task| task.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, StatusCode> {
    let mut tasks = state.tasks.lock().unwrap();

    let task = tasks
        .iter_mut()
        .find(|task| task.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;

    if let Some(name) = payload.name {
        task.name = name;
    }

    if let Some(done) = payload.done {
        task.done = done;
    }

    Ok(Json(task.clone()))
}
pub async fn delete_task(State(state): State<AppState>, Path(id): Path<u32>) -> StatusCode {
    let mut tasks = state.tasks.lock().unwrap();

    let len_before = tasks.len();

    tasks.retain(|task| task.id != id);

    if len_before > tasks.len() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
