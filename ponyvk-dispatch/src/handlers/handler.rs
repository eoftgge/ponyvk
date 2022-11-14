use crate::{context::Context, prelude::CoreResult, responses::response::HandlerResponse, filters::filter::Filter};
use crate::cons::Cons;

use super::callable::Callable;


#[async_trait::async_trait]
pub trait Handler: Send + Sync + 'static {
    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool>;

    async fn handle(&self, ctx: Context) -> CoreResult<HandlerResponse>;
}

#[async_trait::async_trait]
impl Handler for () {
    async fn is_suitable(&self, _: Context) -> CoreResult<bool> {
        Ok(false)
    }

    async fn handle(&self, _: Context) -> CoreResult<HandlerResponse> {
        unreachable!()
    }
}

pub struct ManageHandler<C: Callable, F: Filter> {
    callable: C,
    filter: F,
}

impl<C: Callable, F: Filter> ManageHandler<C, F> {
    pub fn new(callable: C, filter: F) -> Self {
        Self {
            callable, filter
        }
    }
}

#[async_trait::async_trait]
impl<C: Callable, F: Filter> Handler for ManageHandler<C, F> {
    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        self.filter.check(ctx).await
    }

    async fn handle(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        self.callable.call(ctx).await
    }
}

#[async_trait::async_trait]
impl<F: Handler, S: Handler> Handler for Cons<F, S> {
    async fn is_suitable(&self, _: Context) -> CoreResult<bool> {
        Ok(true)
    }

    async fn handle(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        if self.0.is_suitable(ctx.clone()).await? {
            return self.0.handle(ctx).await;
        } else if self.1.is_suitable(ctx.clone()).await? {
            return self.1.handle(ctx).await;
        }

        HandlerResponse::HANDLER_NOT_FOUND
    }
}