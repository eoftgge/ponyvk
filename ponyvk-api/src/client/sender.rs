use crate::errors::APIResult;
use crate::types::{MethodName, MethodParams, MethodResponse};
use async_trait::async_trait;

#[async_trait]
pub trait SenderRequest: Send + Sync + 'static {
    async fn send(&self, name: MethodName, params: MethodParams) -> APIResult<MethodResponse>;
}

#[async_trait]
impl<T, F> SenderRequest for T
where
    T: Fn(MethodName, MethodParams) -> F + Send + Sync + 'static,
    F: std::future::Future<Output = APIResult<MethodResponse>> + Send,
{
    async fn send(&self, name: MethodName, params: MethodParams) -> APIResult<MethodResponse> {
        (*self)(name, params).await
    }
}
