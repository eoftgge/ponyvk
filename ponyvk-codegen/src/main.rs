use crate::generators::objects::GeneratorObjects;

mod generators;
mod models;

fn main() -> anyhow::Result<()> {
    let objects = GeneratorObjects::new("vkschema/account");
    objects.dbg();
    Ok(())
}
