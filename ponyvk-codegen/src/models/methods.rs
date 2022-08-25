use serde::{Deserialize, Serialize};
use std::fmt::Formatter;

#[derive(Debug, Serialize, Deserialize)]
pub struct Schema {
    version: String,
    title: String,
    description: String,
    methods: Vec<Method>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Method {
    name: String,
    parameters: Vec<Parameter>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Parameter {
    name: String,
    #[serde(rename = "type")]
    rtype: Type,
    description: String,
    format: Option<String>,
    items: Option<Items>,
    #[serde(default)]
    required: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Items {
    #[serde(rename = "type")]
    rtype: Type,
    #[serde(rename = "enum")]
    renum: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    String,
    #[serde(rename = "boolean")]
    Bool,
    Int8,
    Int16,
    Int32,
    #[serde(rename = "integer")]
    Int64,
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let ttype = match self {
            Self::String => "String",
            Self::Bool => "bool",
            Self::Int8 => "i8",
            Self::Int16 => "i16",
            Self::Int32 => "i32",
            Self::Int64 => "i64",
        };

        f.write_str(ttype)
    }
}
