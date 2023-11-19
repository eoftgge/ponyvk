use crate::models::property::Property;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Items {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    pub r#type: Option<String>,
    pub r#enum: Option<Vec<String>>,
    pub entity: Option<String>,
    pub format: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum StringInt {
    String(String),
    Integer(i16),
}

#[derive(Deserialize, Debug)]
pub struct Of {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    pub properties: Option<HashMap<String, Property>>,
}
