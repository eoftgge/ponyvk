pub mod context;
pub mod dispatcher;
pub mod errors;
pub mod filters;
pub mod middlewares;
pub mod responses;
pub mod handlers;
pub mod cons;

pub mod prelude {
    // TODO
    pub use super::errors::CoreResult;
}
