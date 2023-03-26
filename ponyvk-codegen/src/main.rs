use std::fs::File;
use crate::generators::objects::GeneratorObjects;

mod models;
mod generators;

fn main() -> anyhow::Result<()> {
    let objects = GeneratorObjects::new("vkschema/account");
    println!("{:?}", objects.inner());
    Ok(())
}
