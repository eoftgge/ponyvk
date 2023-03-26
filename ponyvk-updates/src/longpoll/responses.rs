use serde::Deserialize;

pub type LongPollObject = serde_json::Value;

#[derive(Deserialize, Debug)]
pub struct LongPollUpdate {
    #[serde(rename = "event_id")]
    pub update_id: String,
    #[serde(rename = "type")]
    pub update_type: LongPollType,
    pub group_id: u64,
    pub secret: Option<String>,
    pub object: LongPollObject,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum LongPollType {
    MessageNew,
    MessageEvent,
}

#[derive(Deserialize)]
pub struct LongPollResponse {
    pub ts: String,
    pub updates: Option<Vec<LongPollUpdate>>,
    pub failed: Option<i64>,
}
