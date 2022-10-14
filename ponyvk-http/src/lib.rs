pub mod errors;
pub mod extensions;
pub mod traits;

pub mod prelude {
    pub use crate::errors::{HTTPError, HTTPResult};
    pub use crate::traits::TraitHTTPClient;
    pub use http_types;
}

pub type ArcHTTPClient = std::sync::Arc<dyn prelude::TraitHTTPClient>;
