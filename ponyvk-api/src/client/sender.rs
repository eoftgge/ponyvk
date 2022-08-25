use crate::errors::APIResult;
use crate::types::{MethodName, MethodParams, MethodResponse};
use async_trait::async_trait;

#[async_trait]
pub trait SenderRequest: Send + Sync + 'static {
    async fn send(&self, name: MethodName, params: MethodParams) -> APIResult<MethodResponse>;
}
