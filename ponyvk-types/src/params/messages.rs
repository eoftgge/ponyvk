use serde::Serialize;

#[derive(Serialize)]
pub struct MessagesSendParams {
    pub random_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_id: Option<i64>,
}
