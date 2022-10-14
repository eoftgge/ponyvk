use crate::errors::HTTPResult;
use async_trait::async_trait;
use http_types::{Request, Response};

/// ## Customizable HTTP client
/// Examples:
/// ```rs
/// pub struct ExampleHTTPClient {
///     client: HTTPClient,
/// }
///
/// #[async_trait]
/// impl BaseHTTPClient for ExampleHTTPClient {
///     async fn send(&self, request: Request) -> HTTPResult<Response> {
///         // ~* send a request to server *~
///     }
/// }
/// ```
#[async_trait]
pub trait TraitHTTPClient: Send + Sync + 'static {
    async fn send(&self, request: Request) -> HTTPResult<Response>;
}
