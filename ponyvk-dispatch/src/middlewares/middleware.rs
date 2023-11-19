use std::future::Future;
use crate::cons::Cons;
use crate::context::Context;
use crate::errors::HandlerResult;

pub type MiddlewarePostResult = HandlerResult<()>;
pub type MiddlewarePreResult = HandlerResult<bool>; // todo: maybe normalniy result pre sdelat..

pub trait Middleware: Send + Sync + 'static {
    fn execute_pre_process(&self, _: Context) -> impl Future<Output = MiddlewarePreResult> + Send {
        async {
            Ok(true)
        }
    }

    fn execute_post_process(&self, _: Context) -> impl Future<Output = MiddlewarePostResult> + Send {
        async {
            Ok(())
        }
    }
}

impl Middleware for () {}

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
