use std::fs::File;
use std::path::PathBuf;
use crate::models::objects::SchemaObjects;

pub struct GeneratorObjects {
    objects: SchemaObjects
}

impl GeneratorObjects {
    pub fn new(dir: &str) -> Self {
        let path = generate_path(dir);
        Self {
            objects: read_file(path)
        }
    }

    pub fn inner(&self) -> &SchemaObjects {
        &self.objects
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