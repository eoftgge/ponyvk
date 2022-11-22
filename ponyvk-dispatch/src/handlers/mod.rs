pub mod callable;
pub mod handler;

pub mod prelude {
    pub use super::callable::Callable;
    pub use super::handler::{Handler, Route};
}
