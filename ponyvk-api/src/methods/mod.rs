use crate::context::APIRequestContext;

pub mod messages;

pub mod prelude {
    pub use super::messages::*;
}

use self::prelude::*;

impl APIRequestContext {
    pub fn messages(&self) -> MethodsMessages {
        MethodsMessages::new(self.clone())
    }
}
