use crate::models::types::VKType;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug, Clone)]
pub struct SchemaObjects {
    pub definitions: HashMap<String, Definition>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Definition {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    #[serde(rename = "type")]
    pub variant_type: Option<VariantType>,
    #[serde(rename = "enum")]
    pub enum_any: Option<Vec<EnumType>>,
    #[serde(rename = "enumNames")]
    pub enum_names: Option<Vec<String>>,
    #[serde(rename = "allOf")]
    pub all_of: Option<Vec<Of>>,
    #[serde(rename = "oneOf")]
    pub one_of: Option<Vec<Of>>,
    pub properties: Option<HashMap<String, Property>>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Property {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    #[serde(rename = "type")]
    pub variant_type: Option<VariantType>,
    #[serde(rename = "enum")]
    pub enum_any: Option<Vec<EnumType>>,
    #[serde(rename = "enumNames")]
    pub enum_names: Option<Vec<String>>,
    pub minimum: Option<i64>,
    pub items: Option<Items>,
    pub description: Option<String>,
    pub format: Option<String>,
    #[serde(default)] // if property hasn't required then set required -> false
    pub required: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Items {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Of {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    pub properties: Option<HashMap<String, Property>>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum EnumType {
    Int(i16),
    Text(String),
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum VariantType {
    Type(VKType),
    Vec(Vec<VKType>),
}
