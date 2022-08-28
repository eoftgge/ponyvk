use crate::models::types::VKType;
use std::fmt::Formatter;

pub struct RustType {
    rust_type: String,
    is_generic: bool,
}

impl RustType {
    pub fn set_generic(&mut self, str: String) {
        if !self.is_generic {
            unreachable!()
        }

        self.rust_type.push('<');
        self.rust_type.push_str(&str);
        self.rust_type.push('>');
    }
}

impl std::fmt::Display for RustType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.rust_type)
    }
}

impl From<VKType> for RustType {
    fn from(vk_type: VKType) -> Self {
        let (rust_type, is_generic) = match vk_type {
            VKType::String => ("String", false),
            VKType::Object => unreachable!(),
            VKType::Enum => unreachable!("to rust"),
            VKType::Array => ("Vec", true),
            VKType::Boolean => ("bool", false),
            VKType::Integer => ("i64", false),
            VKType::Number => ("i32", false),
        };

        Self {
            is_generic,
            rust_type: rust_type.into(),
        }
    }
}
