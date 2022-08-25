pub mod api;
pub mod client;
pub mod context;
pub mod error_dispatcher;
pub mod errors;
pub mod options;
pub mod tokens;
pub mod types;
pub mod utils;

pub mod prelude {
    pub use crate::api::API;
    pub use crate::tokens::token::{BotSingleGetToken, UserSingleGetToken};
}

pub const API_VERSION: &str = "5.131";
pub const API_LANG: &str = "ru";
