use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub struct RequestParams<T> {
    #[serde(rename = "lang")]
    pub language: Arc<str>,
    pub access_token: String,
    #[serde(rename = "v")]
    pub version: Arc<str>,
    #[serde(flatten)]
    pub flatten: T,
}
