use crate::cons::Cons;
use crate::{context::Context, filters::filter::Filter, prelude::DispatchResult};

use super::callable::Callable;

#[async_trait::async_trait]
pub trait Handler: Send + Sync + 'static {
    async fn is_suitable(&self, ctx: Context) -> DispatchResult<bool>;

    async fn handle(&self, ctx: Context) -> DispatchResult<()>;
}

#[async_trait::async_trait]
impl Handler for () {
    async fn is_suitable(&self, _: Context) -> DispatchResult<bool> {
        Ok(false)
    }

    async fn handle(&self, _: Context) -> DispatchResult<()> {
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

#[async_trait::async_trait]
impl<C: Callable, F: Filter> Handler for Route<C, F> {
    async fn is_suitable(&self, ctx: Context) -> DispatchResult<bool> {
        self.filter.check(ctx).await
    }

    async fn handle(&self, ctx: Context) -> DispatchResult<()> {
        self.callable.call(ctx).await
    }
}

#[async_trait::async_trait]
impl<F: Handler, S: Handler> Handler for Cons<F, S> {
    async fn is_suitable(&self, _: Context) -> DispatchResult<bool> {
        Ok(true)
    }

    async fn handle(&self, ctx: Context) -> DispatchResult<()> {
        if self.0.is_suitable(ctx.clone()).await? {
            return self.0.handle(ctx).await;
        } else if self.1.is_suitable(ctx.clone()).await? {
            return self.1.handle(ctx).await;
        }

        Ok(())
    }
}
