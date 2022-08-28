pub mod context;
pub mod dispatcher;
pub mod errors;
pub mod filters;
pub mod middlewares;
pub mod registrar;
pub mod responses;

pub mod prelude {
    // TODO
    pub use super::errors::CoreResult;
}
