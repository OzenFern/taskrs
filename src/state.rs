use crate::models::task::Task;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,
    pub next_id: Arc<AtomicU32>,
}

impl AppState {
    pub fn new(tasks: Vec<Task>) -> AppState {
        let next_id = tasks.len() as u32;

        AppState {
            tasks: Arc::new(Mutex::new(tasks)),
            next_id: Arc::new(AtomicU32::new(next_id)),
        }
    }
}
