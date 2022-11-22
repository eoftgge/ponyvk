use crate::errors::HttpResult;
use http_types::{Request, Response};

/// ## Customizable HTTP client
/// Examples:
/// ```rs
/// pub struct ExampleHTTPClient {
///     client: HTTPClient,
/// }
///
/// #[async_trait]
/// impl SenderHttpClient for ExampleHTTPClient {
///     async fn send(&self, request: Request) -> HTTPResult<Response> {
///         // ~* send a request to server *~
///     }
/// }
/// ```
#[async_trait::async_trait]
pub trait SenderHttpClient: Send + Sync + 'static {
    async fn send(&self, request: Request) -> HttpResult<Response>;
}
