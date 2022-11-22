use ponyvk_api::errors::HandlerResult;
use std::future::Future;

use crate::context::Context;

pub trait Callable: Send + Sync + 'static {
    async fn call(&self, ctx: Context) -> HandlerResult<()>;
}

impl<Func, Fut> Callable for Func
where
    Func: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = HandlerResult<()>> + Send + Sync,
{
    async fn call(&self, ctx: Context) -> HandlerResult<()> {
        (self)(ctx).await
    }
}
