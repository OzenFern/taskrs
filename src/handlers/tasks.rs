use crate::error::AppError;
use crate::models::auth::CurrentUser;
use crate::models::task::{CreateTask, Page, QueryTask, Task, UpdateTask};
use crate::state::AppState;
use axum::Extension;
use axum::extract::{Json, Path, Query, State};
use axum::http::StatusCode;
use sqlx::{AssertSqlSafe, query, query_as, query_scalar};
use tracing::instrument;

#[instrument]
fn check_title(title: &str) -> Result<String, AppError> {
    let title = title.trim();

    if title.is_empty() {
        return Err(AppError::BadRequest("title is required".into()));
    }

    if title.chars().count() > 255 {
        return Err(AppError::BadRequest(
            "title must be at the most 255 chars long".into(),
        ));
    }

    Ok(title.to_string())
}

#[instrument(skip(state))]
pub async fn list_tasks(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Query(params): Query<QueryTask>,
) -> Result<Json<Page>, AppError> {
    let limit = params.limit.unwrap_or(50).clamp(1, 100);
    let current_page = params.page.unwrap_or(1).max(1);
    let offset = current_page.saturating_sub(1) * limit;
    let sort = if params.descending.unwrap_or(false) {
        "ASC"
    } else {
        "DESC"
    };

    let sql = format!(
        "
        SELECT id, name, done FROM user_tasks
        WHERE ($1::BOOLEAN IS NULL OR done = $1) AND user_id = $2
        ORDER BY id {sort}
        LIMIT $3
        OFFSET $4"
    );

    let (tasks, total) = tokio::try_join!(
        query_as::<_, Task>(AssertSqlSafe(sql))
            .bind(params.done)
            .bind(current_user.id)
            .bind(limit as i64)
            .bind(offset as i64)
            .fetch_all(&state.db),
        query_scalar::<_, i64>(
            "
        SELECT COUNT(*) FROM user_tasks
        WHERE ($1::BOOLEAN IS NULL OR done = $1)"
        )
        .bind(params.done)
        .fetch_one(&state.db)
    )?;

    Ok(Json(Page {
        total_pages: total,
        limit,
        current_page,
        items: tasks,
    }))
}

#[instrument(skip(state))]
pub async fn create_task(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    let title = check_title(&payload.name)?;

    let task = query_as::<_, Task>(
        "
        INSERT INTO user_tasks (name, user_id)
        VALUES ($1, $2)
        RETURNING id, name, done",
    )
    .bind(title)
    .bind(current_user.id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(task)))
}
#[instrument(skip(state))]
pub async fn get_task(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Task>, AppError> {
    let task = query_as::<_, Task>(
        "
        SELECT id, name, done
        FROM user_tasks
        WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(current_user.id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(task))
}
#[instrument(skip(state))]
pub async fn update_task(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, AppError> {
    let title = payload.name.as_deref().map(check_title).transpose()?;
    let task = query_as::<_, Task>(
        "
        UPDATE user_tasks SET
        name = COALESCE($1, name), done = COALESCE($2, done)
        WHERE id = $3 AND user_id = $4
        RETURNING id, name, done",
    )
    .bind(title)
    .bind(payload.done)
    .bind(id)
    .bind(current_user.id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(task))
}
#[instrument(skip(state))]
pub async fn delete_task(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    match query(
        "
    DELETE FROM user_tasks
    WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(current_user.id)
    .execute(&state.db)
    .await?
    .rows_affected()
    {
        1 => Ok(StatusCode::NO_CONTENT),
        _ => Err(AppError::NotFound),
    }
}
