use std::collections::HashMap;
use serde::Deserialize;
use crate::models::definition::Definition;

#[derive(Deserialize, Debug)]
pub struct SchemaResponses {
    pub title: String,
    pub definitions: HashMap<String, Definition>
}