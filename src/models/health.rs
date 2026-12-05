use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct HealthResponse {
    pub status: Status,
    #[serde(flatten)]
    payload: HealthPayload,
    pub timestamp: DateTime<Utc>,
}
#[derive(Serialize, Debug, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Alive,
    Ready,
    NotReady,
}

#[derive(Serialize, Debug)]
#[serde(untagged)]
enum HealthPayload {
    Live { uptime: u64 },
    Ready { checks: DatabaseCheck },
}

#[derive(Serialize, Debug)]
pub struct DatabaseCheck {
    pub status: CheckStatus,
    pub latency_ms: u128,
}

#[derive(Serialize, Debug, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Up,
    Down,
}

impl HealthResponse {
    pub fn live(uptime: u64) -> Self {
        Self {
            status: Status::Alive,
            payload: HealthPayload::Live { uptime },
            timestamp: Utc::now(),
        }
    }

    pub fn ready(status: Status, checks: DatabaseCheck) -> Self {
        Self {
            status,
            payload: HealthPayload::Ready { checks },
            timestamp: Utc::now(),
        }
    }
}
