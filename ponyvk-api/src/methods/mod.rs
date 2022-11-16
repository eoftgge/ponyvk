use crate::methods::prelude::*;

pub mod messages;

pub mod prelude {
    pub use super::messages::*;
}

pub trait Categories {
    fn messages(&self) -> MethodsMessages;
}
