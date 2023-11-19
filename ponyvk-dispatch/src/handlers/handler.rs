use std::future::Future;
use crate::cons::Cons;
use crate::errors::HandlerResult;
use crate::{context::Context, filters::filter::Filter};
use std::ops::ControlFlow;

use super::callable::Callable;

pub trait Handler: Send + Sync + 'static {
    fn handle(&self, ctx: Context) -> impl Future<Output = HandlerResult<ControlFlow<()>>> + Send;
}

impl Handler for () {
    async fn handle(&self, _: Context) -> HandlerResult<ControlFlow<()>> {
        Ok(ControlFlow::Continue(()))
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
    async fn handle(&self, ctx: Context) -> HandlerResult<ControlFlow<()>> {
        if !self.filter.check(ctx.clone()).await? {
            return Ok(ControlFlow::Continue(()));
        }

        self.callable.call(ctx).await?;
        Ok(ControlFlow::Break(()))
    }
}

impl<F: Handler, S: Handler> Handler for Cons<F, S> {
    async fn handle(&self, ctx: Context) -> HandlerResult<ControlFlow<()>> {
        if let ControlFlow::Break(()) = self.0.handle(ctx.clone()).await? {
            return Ok(ControlFlow::Break(()));
        } else if let ControlFlow::Break(()) = self.1.handle(ctx).await? {
            return Ok(ControlFlow::Break(()));
        }

        Ok(ControlFlow::Continue(()))
    }
}
