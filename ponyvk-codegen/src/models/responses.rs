use crate::models::definition::Definition;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
pub struct SchemaResponses {
    pub title: String,
    pub definitions: HashMap<String, Definition>,
}
