pub mod callback;
pub mod errors;
pub mod poll;
pub mod stream;

pub mod prelude {
    pub use crate::errors::UpdatesResult;
    pub use crate::poll::bot::BotPolling;
}
