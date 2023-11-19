use crate::models::property::Property;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct SchemaMethods {
    pub version: String,
    pub title: String,
    pub description: String,
    pub methods: Vec<Method>,
}

#[derive(Deserialize, Debug)]
pub struct Method {
    pub name: String,
    pub responses: Responses,
    pub description: Option<String>,
    pub parameters: Option<Vec<Property>>,
}

#[derive(Deserialize, Debug)]
pub struct Responses {
    pub response: Response,
}

#[derive(Deserialize, Debug)]
pub struct Response {
    #[serde(rename = "$ref")]
    pub reference: String,
}
