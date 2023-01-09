pub mod callback;
pub mod errors;
pub mod longpoll;
pub mod stream;

pub mod prelude {
    pub use crate::errors::UpdatesResult;
    pub use crate::longpoll::bot::BotLongPoll;
}
