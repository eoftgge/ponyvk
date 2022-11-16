use serde::Serialize;

#[derive(Serialize)]
pub struct RequestParams<'a, T> {
    #[serde(rename = "lang")]
    pub language: &'a str,
    pub access_token: String,
    #[serde(rename = "v")]
    pub version: &'a str,
    #[serde(flatten)]
    pub flatten: T,
}
