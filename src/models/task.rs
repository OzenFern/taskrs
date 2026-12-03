use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone, Debug)]
pub struct Task {
    pub id: u32,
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
