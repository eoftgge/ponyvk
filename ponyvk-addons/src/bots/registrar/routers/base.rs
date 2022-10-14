use async_trait::async_trait;
use ponyvk_core::context::Context;
use ponyvk_core::errors::CoreResult;
use ponyvk_core::responses::response::HandlerResponse;
use std::future::Future;

#[async_trait]
pub trait BaseHandlerFn: Send + Sync + 'static {
    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse>;
}

#[async_trait]
impl<T, F> BaseHandlerFn for T
where
    T: Fn(Context) -> F + Send + Sync + 'static,
    F: Future<Output = CoreResult<HandlerResponse>> + Send + 'static,
{
    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        (self)(ctx).await
    }
}
