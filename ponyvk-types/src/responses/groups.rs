use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct GroupsGetLongPollServerResponse {
    pub key: String,
    pub server: String,
    pub ts: String,
}
