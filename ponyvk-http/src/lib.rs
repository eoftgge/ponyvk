pub mod errors;
pub mod extensions;
pub mod http;

pub mod prelude {
    pub use crate::errors::{HttpError, HTTPResult};
    pub use crate::http::SenderHttpClient;
    pub use http_types;
}

pub type ArcHTTPClient = std::sync::Arc<dyn prelude::SenderHttpClient>;
