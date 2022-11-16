use std::future::Future;

use crate::{context::Context, prelude::DispatchResult};

#[async_trait::async_trait]
pub trait Callable: Send + Sync + 'static {
    async fn call(&self, ctx: Context) -> DispatchResult<()>;
}

#[async_trait::async_trait]
impl<Func, Fut> Callable for Func
where
    Func: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = DispatchResult<()>> + Send + Sync,
{
    async fn call(&self, ctx: Context) -> DispatchResult<()> {
        (self)(ctx).await
    }
}
