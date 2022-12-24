#![feature(return_position_impl_trait_in_trait)]
#![feature(async_fn_in_trait)]
#![feature(type_changing_struct_update)]
#![feature(associated_type_defaults)]
#![allow(incomplete_features)]

pub mod cons;
pub mod context;
pub mod dispatching;
pub mod errors;
pub mod filters;
pub mod handlers;
pub mod middlewares;
mod routers;

pub mod prelude {
    // TODO
    pub use crate::context::prelude::*;
    pub use crate::dispatching::prelude::*;
    pub use crate::errors::DispatchResult;
}
