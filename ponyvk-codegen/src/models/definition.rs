use crate::models::property::Property;
use crate::models::types::{Of, StringInt};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Definition {
    pub r#type: String,
    pub properties: Option<HashMap<String, Property>>,
    pub r#enum: Option<Vec<StringInt>>,
    pub enum_names: Option<Vec<String>>,
    pub all_of: Option<Vec<Of>>,
    pub one_of: Option<Vec<Of>>,
}
