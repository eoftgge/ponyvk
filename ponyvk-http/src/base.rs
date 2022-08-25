use crate::errors::HTTPResult;
use async_trait::async_trait;
use dyn_clone::{clone_trait_object, DynClone};
use http_types::{Request, Response};

/// ## Customizable http client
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
pub trait BaseHTTPClient: DynClone + Send + Sync + 'static {
    async fn send(&self, request: Request) -> HTTPResult<Response>;
}

clone_trait_object!(BaseHTTPClient);
