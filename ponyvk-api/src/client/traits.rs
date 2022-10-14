use crate::client::context::RequestContext;
use crate::types::{ArcSenderRequest, MethodName, MethodParams};
use ponyvk_http::ArcHTTPClient;

pub trait TraitAPIClient: Send + Sync + 'static {
    fn http_client(&self) -> ArcHTTPClient;
    fn sender_request(&self) -> ArcSenderRequest;
    fn create_request(&self, method_name: MethodName, params: MethodParams) -> RequestContext;
}
