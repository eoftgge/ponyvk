use serde::Deserialize;

#[derive(Deserialize)]
pub struct LongPollResponse {
    pub ts: String,
    pub updates: Option<Vec<serde_json::Value>>,
    pub failed: Option<i64>,
}
