use std::sync::Arc;
use serde::Serialize;

#[derive(Serialize)]
pub struct RequestParams {
    #[serde(rename = "lang")]
    pub language: Arc<str>,
    pub access_token: String,
    #[serde(rename = "v")]
    pub version: Arc<str>,
    #[serde(flatten)]
    pub others: serde_json::Value,
}
