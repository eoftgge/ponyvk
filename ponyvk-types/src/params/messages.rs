use serde::Serialize;

#[derive(Serialize)]
pub struct MessagesSendParams<'a> {
    pub random_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_id: Option<i64>,
}
