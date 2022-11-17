use crate::categories::prelude::MethodsMessages;
use crate::context::APIContext;

pub trait CategoriesContext {
    fn messages(&self) -> MethodsMessages;
}

impl CategoriesContext for APIContext {
    fn messages(&self) -> MethodsMessages {
        MethodsMessages::new(self.clone())
    }
}
