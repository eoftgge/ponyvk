use crate::errors::HandlerResult;
use std::future::Future;

use crate::context::Context;

pub trait Callable: Send + Sync + 'static {
    fn call(&self, ctx: Context) -> impl Future<Output = HandlerResult<()>> + Send;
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
