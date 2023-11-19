use crate::models::types::{Items, Of, StringInt};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    pub name: Option<String>,
    pub r#type: Option<String>,
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    pub description: Option<String>,
    pub r#enum: Option<Vec<StringInt>>,
    pub enum_names: Option<Vec<String>>,
    pub items: Option<Items>,
    pub format: Option<String>,
    pub required: Option<bool>,
    pub all_of: Option<Vec<Of>>,
    pub one_of: Option<Vec<Of>>,
}
