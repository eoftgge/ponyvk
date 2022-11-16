use std::future::Future;

use crate::{context::Context, prelude::CoreResult};

#[async_trait::async_trait]
pub trait Callable: Send + Sync + 'static {
    async fn call(&self, ctx: Context) -> CoreResult<()>;
}

#[async_trait::async_trait]
impl<Func, Fut> Callable for Func
where
    Func: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = CoreResult<()>> + Send + Sync,
{
    async fn call(&self, ctx: Context) -> CoreResult<()> {
        (self)(ctx).await
    }
}
