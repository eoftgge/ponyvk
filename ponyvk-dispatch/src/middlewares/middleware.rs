use crate::cons::Cons;
use crate::context::Context;
use crate::errors::DispatchResult;
use async_trait::async_trait;

pub type MiddlewarePostResult = DispatchResult<()>;
pub type MiddlewarePreResult = DispatchResult<bool>; // todo: maybe normalniy result pre sdelat..

#[async_trait]
pub trait Middleware: Send + Sync + 'static {
    async fn execute_pre_process(&self, _: Context) -> MiddlewarePreResult {
        Ok(true)
    }

    async fn execute_post_process(&self, _: Context) -> MiddlewarePostResult {
        Ok(())
    }
}

impl Middleware for () {}

#[async_trait::async_trait]
impl<F: Middleware, S: Middleware> Middleware for Cons<F, S> {
    async fn execute_pre_process(&self, ctx: Context) -> MiddlewarePreResult {
        if !self.0.execute_pre_process(ctx.clone()).await? {
            return Ok(false);
        }

        self.1.execute_pre_process(ctx).await
    }

    async fn execute_post_process(&self, ctx: Context) -> MiddlewarePostResult {
        self.0.execute_post_process(ctx.clone()).await?;
        self.1.execute_post_process(ctx).await
    }
}
