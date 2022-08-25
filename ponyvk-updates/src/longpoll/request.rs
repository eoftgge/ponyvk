use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct GroupsGetLongPollServerResponse {}

#[derive(Debug, Serialize, Clone)]
pub struct RequestData {
    pub act: String,
    pub key: String,
    pub ts: String,
    pub wait: u8,
    #[serde(skip)]
    pub mode: Option<u8>,
    #[serde(skip)]
    pub version: Option<u8>,
}
