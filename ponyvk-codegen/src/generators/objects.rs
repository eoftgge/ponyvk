use crate::parser::objects::TyVariant;

pub struct GeneratorObject {
    pub results: Vec<TyVariant>,
    pub scope: codegen::Scope,
}

impl GeneratorObject {
    pub fn new(results: Vec<TyVariant>) -> Self {
        Self {
            results,
            scope: codegen::Scope::new(),
        }
    }
}
