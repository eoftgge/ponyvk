pub mod dispatcher;
pub mod error_handlers;

pub mod prelude {
    pub use super::dispatcher::{
        Dispatcher, ProcessEvent as _, PushHandler as _, PushMiddleware as _,
    };
}
