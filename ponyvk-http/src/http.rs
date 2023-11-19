use crate::errors::{HttpError, HttpResult};

pub type Error = HttpError;
pub type Request = http_types::Request;
pub type Response = http_types::Response;

/// ## Customizable HTTP client
/// Examples:
/// ```rs
/// pub struct ExampleHTTPClient {
///     client: HTTPClient,
/// }
///
/// #[async_trait]
/// impl SenderRequest for ExampleHTTPClient {
///     async fn send(&self, request: Request) -> HTTPResult<Response> {
///         // ~* send a request to server *~
///     }
/// }
/// ```
#[async_trait::async_trait]
pub trait SenderRequest: Send + Sync + 'static {
    async fn send(&self, request: Request) -> HttpResult<Response>;
}
