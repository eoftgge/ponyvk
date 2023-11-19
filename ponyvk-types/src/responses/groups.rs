use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct GetLongPollServerResponse {
    pub key: String,
    pub server: String,
    pub ts: String,
}
