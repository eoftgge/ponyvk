use serde::Serialize;

#[derive(Serialize)]
pub struct MessagesSendParams {
    pub random_id: i64,
    #[serde(skip)]
    pub message: Option<String>,
    #[serde(skip)]
    pub peer_id: Option<i64>,
}
