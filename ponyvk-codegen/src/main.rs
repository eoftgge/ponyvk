use crate::parser::objects::ParserObject;

pub mod generators;
pub mod models;
pub mod parser;
pub mod utils;

pub const URL_OBJECTS: &str =
    "https://raw.githubusercontent.com/VKCOM/vk-api-schema/master/objects.json";
pub const URL_RESPONSES: &str =
    "https://raw.githubusercontent.com/VKCOM/vk-api-schema/master/responses.json";
pub const URL_METHODS: &str =
    "https://raw.githubusercontent.com/VKCOM/vk-api-schema/master/methods.json";

fn main() -> anyhow::Result<()> {
    let objects = ureq::get(URL_OBJECTS)
        .call()?
        .into_json::<models::objects::SchemaObjects>()?;
    let mut parser = ParserObject::new(objects);
    parser.parse();
    parser.print();

    Ok(())
}
