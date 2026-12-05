use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize, Clone, Debug, FromRow)]
pub struct Task {
    pub id: i64,
    pub name: String,
    pub done: bool,
}

#[derive(Deserialize, Debug)]
pub struct CreateTask {
    pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct UpdateTask {
    pub name: Option<String>,
    pub done: Option<bool>,
}

#[derive(Deserialize, Debug)]
pub struct QueryTask {
    pub done: Option<bool>,
    pub descending: Option<bool>,
    pub limit: Option<usize>,
    pub page: Option<usize>,
}

#[derive(Serialize, Debug)]
pub struct Page {
    pub total_pages: i64,
    pub current_page: usize,
    pub limit: usize,
    pub items: Vec<Task>,
}
