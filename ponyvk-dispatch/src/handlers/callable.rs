use std::future::Future;

use crate::{prelude::CoreResult, responses::response::HandlerResponse, context::Context};

#[async_trait::async_trait]
pub trait Callable: Send + Sync + 'static {
    async fn call(&self, ctx: Context) -> CoreResult<HandlerResponse>;
}

#[async_trait::async_trait]
impl<Func, Fut> Callable for Func where
    Func: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = CoreResult<HandlerResponse>> + Send + Sync
{
    async fn call(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        (self)(ctx).await
    }
}