use crate::models::objects::{Definition, EnumType, Property, SchemaObjects, VariantType};
use crate::utils::references::get_ty_from_reference;
use crate::utils::types::RustType;
use convert_case::Case::Pascal;
use convert_case::Casing;
use std::collections::HashMap;

#[derive(Debug)]
pub struct TyEnum {
    pub enum_name: String,
    pub names: Vec<String>,
    pub values: Vec<i16>, // may be empty
}

#[derive(Debug)]
pub struct TyObject {}

#[derive(Debug)]
pub enum TyVariant {
    Enum(TyEnum),
    Ref(String),
    Object(TyObject),
    AllOf(String),
    Alias(String, String),
}

#[derive(Debug)]
pub struct TyProperty {
    pub name: String,
    pub value: TyVariant,
}

pub struct ParserObject {
    schema: SchemaObjects,
    map: HashMap<String, Vec<TyProperty>>,
}

impl ParserObject {
    pub fn new(schema: SchemaObjects) -> Self {
        Self {
            schema,
            map: HashMap::new(),
        }
    }

    pub fn get_ty_enum(
        &self,
        enum_name: String,
        vec_enum: Vec<EnumType>,
        def: Option<Definition>,
        prop: Option<Property>,
    ) -> TyVariant {
        let mut names = Vec::new();
        let mut values = Vec::new();

        def.map(|def| {
            def.enum_names.map(|mnames| {
                for name in mnames {
                    names.push(name.to_case(Pascal));
                }
            })
        });

        prop.map(|prop| {
            prop.enum_names.map(|mnames| {
                for name in mnames {
                    names.push(name.to_case(Pascal));
                }
            })
        });

        for enum_type in vec_enum {
            match enum_type {
                EnumType::Int(value) => {
                    values.push(value);
                }
                EnumType::Text(name) => names.push(name.to_case(Pascal)),
            }
        }

        TyVariant::Enum(TyEnum {
            enum_name,
            names,
            values,
        })
    }

    pub fn get_ty_object(&self, objects: HashMap<String, Property>) -> TyVariant {
        for (_name, _prop) in objects {}

        TyVariant::Object(TyObject {})
    }

    pub fn get_ty_of(&self) -> TyVariant {
        TyVariant::AllOf(String::new())
    }

    pub fn get_ty_variant(&self, name: String, def: Definition) -> TyVariant {
        if let Some(ref venum) = def.enum_any {
            return self.get_ty_enum(name.to_case(Pascal), venum.clone(), Some(def.clone()), None);
        } else if let Some(objects) = def.properties {
            return self.get_ty_object(objects);
        } else if let Some(reference) = def.reference {
            return TyVariant::Ref(get_ty_from_reference(reference));
        } else if let Some(_all_of) = def.all_of {
            return self.get_ty_of();
        } else if let Some(_one_of) = def.one_of {
            return self.get_ty_of();
        } else if let Some(VariantType::Type(vk_type)) = def.variant_type {
            return TyVariant::Alias(name.to_case(Pascal), RustType::from(vk_type).to_string());
        }

        unreachable!()
    }

    pub fn parse(&mut self) {
        let definitions = &self.schema.definitions;

        for (name, def) in definitions {
            let category = name
                .split('_')
                .collect::<Vec<_>>()
                .first()
                .unwrap()
                .to_string();
            let object = TyProperty {
                name: name.to_case(Pascal),
                value: self.get_ty_variant(name.clone(), def.clone()),
            };
            let value = self.map.entry(category).or_default();

            value.push(object);
        }
    }

    pub fn print(&self) {
        println!("{:?}", self.map);
    }
}
