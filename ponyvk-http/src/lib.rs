pub mod base;
pub mod errors;
pub mod extensions;

pub mod prelude {
    pub use crate::base::BaseHTTPClient;
    pub use crate::errors::{BaseHTTPError, HTTPError, HTTPResult};
    pub use http_types;
}

pub type ArcHTTPClient = std::sync::Arc<dyn prelude::BaseHTTPClient>;
