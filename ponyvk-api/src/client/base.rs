use crate::client::context::RequestContext;
use crate::types::{ArcSenderRequest, MethodName, MethodParams};
use dyn_clone::{clone_trait_object, DynClone};
use ponyvk_http::ArcHTTPClient;

pub trait BaseAPIClient: DynClone + Send + Sync + 'static {
    fn http_client(&self) -> ArcHTTPClient;
    fn sender_request(&self) -> ArcSenderRequest;
    fn create_request(&self, method_name: MethodName, params: MethodParams) -> RequestContext;
}

clone_trait_object!(BaseAPIClient);
