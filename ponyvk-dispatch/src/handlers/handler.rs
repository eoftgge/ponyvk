use crate::cons::Cons;
use crate::{context::Context, filters::filter::Filter};
use ponyvk_api::errors::HandlerResult;

use super::callable::Callable;

pub trait Handler: Send + Sync + 'static {
    async fn is_suitable(&self, ctx: Context) -> HandlerResult<bool>;

    async fn handle(&self, ctx: Context) -> HandlerResult<()>;
}

impl Handler for () {
    async fn is_suitable(&self, _: Context) -> HandlerResult<bool> {
        Ok(false)
    }

    async fn handle(&self, _: Context) -> HandlerResult<()> {
        unreachable!()
    }
}

pub struct Route<C: Callable, F: Filter> {
    callable: C,
    filter: F,
}

impl<C: Callable, F: Filter> Route<C, F> {
    pub fn new(callable: C, filter: F) -> Self {
        Self { callable, filter }
    }
}

impl<C: Callable, F: Filter> Handler for Route<C, F> {
    async fn is_suitable(&self, ctx: Context) -> HandlerResult<bool> {
        Ok(self.filter.check(ctx).await?)
    }

    async fn handle(&self, ctx: Context) -> HandlerResult<()> {
        self.callable.call(ctx).await
    }
}

impl<F: Handler, S: Handler> Handler for Cons<F, S> {
    async fn is_suitable(&self, _: Context) -> HandlerResult<bool> {
        Ok(true)
    }

    async fn handle(&self, ctx: Context) -> HandlerResult<()> {
        if self.0.is_suitable(ctx.clone()).await? {
            return self.0.handle(ctx).await;
        } else if self.1.is_suitable(ctx.clone()).await? {
            return self.1.handle(ctx).await;
        }

        Ok(())
    }
}
