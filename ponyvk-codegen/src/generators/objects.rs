use crate::models::objects::SchemaObjects;
use crate::models::types::StringInt;
use convert_case::{Case, Casing};
use std::fs::File;
use std::path::{Path, PathBuf};

pub struct GeneratorObjects {
    objects: SchemaObjects,
}

#[derive(Debug)]
pub struct ObjectGenerated {
    name: String,
    code: codegen::Scope,
}

impl GeneratorObjects {
    pub fn new(dir: &str) -> Self {
        let path = generate_path(dir);
        Self {
            objects: read_file(path),
        }
    }

    pub fn dbg(self) -> Vec<ObjectGenerated> {
        let objects = Vec::new();
        for (name, objects) in self.objects.definitions {
            check_type(objects.r#type);
        }
        objects
    }
}

fn check_type(object_type: String) {
    match object_type.as_str() {
        "integer" => {}
        "object" => {}
        "array" => {}
        "boolean" => {}
        "string" => {}
        _ => {}
    }
}

fn generate_path(dir: &str) -> PathBuf {
    let mut path = std::path::PathBuf::from(dir);
    path.push("objects.json");

    if !path.is_file() {
        panic!("path isn't file ({path:?})")
    }

    path
}

fn read_file(path: PathBuf) -> SchemaObjects {
    let reader = File::open(path).expect("file doesn't exists..");
    serde_json::from_reader(reader).expect("error in deserialize")
}

fn generate_objects(dir: &str) {
    println!("Generating objects...");
    let objects = GeneratorObjects::new(dir);
}
