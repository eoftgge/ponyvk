pub mod categories;
pub mod client;
pub mod errors;
pub mod local_macros;
pub mod tokens;
pub mod types;

pub mod prelude {
    pub use crate::client::API;
    pub use crate::errors::APIResult;
}

pub const API_VERSION: &str = "5.131";
pub const API_LANG: &str = "ru";
