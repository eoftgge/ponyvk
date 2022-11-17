pub mod api;
pub mod categories;
pub mod context;
pub mod errors;
pub mod local_macros;
pub mod requests;
pub mod tokens;
pub mod types;

pub mod prelude {
    pub use crate::api::API;
    pub use crate::errors::APIResult;
}

pub const API_VERSION: &str = "5.131";
pub const API_LANG: &str = "ru";
