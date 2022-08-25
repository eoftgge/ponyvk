use serde::Serialize;

#[derive(Serialize)]
pub struct RequestParams {
    #[serde(rename = "lang")]
    pub language: String,
    pub access_token: String,
    #[serde(rename = "v")]
    pub version: String,
    #[serde(flatten)]
    pub others: serde_json::Value,
}
