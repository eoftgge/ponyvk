use crate::cons::{Cons, HCons};
use crate::context::Context;
use crate::errors::DispatchResult;
use crate::handlers::handler::Handler;
use crate::middlewares::middleware::Middleware;
use ponyvk_api::context::APIContext;
use ponyvk_updates::Update;
use std::sync::Arc;

pub struct Dispatcher<H: Handler, M: Middleware> {
    handlers: H,
    middlewares: M,
    api_ctx: APIContext,
}

impl<H: Handler, M: Middleware> Dispatcher<H, M> {
    pub fn new(api_ctx: APIContext, handlers: H, middlewares: M) -> Self {
        Self {
            api_ctx,
            handlers,
            middlewares,
        }
    }

    pub fn into_arc(self) -> Arc<Self> {
        Arc::new(self)
    }
}

#[async_trait::async_trait]
pub trait ProcessEvent {
    async fn process_event(&self, raw_event: Update) -> DispatchResult<()>;
}

#[async_trait::async_trait]
impl<H: Handler, M: Middleware> ProcessEvent for Dispatcher<H, M> {
    async fn process_event(&self, raw_event: Update) -> DispatchResult<()> {
        let ctx = Context::new(raw_event, self.api_ctx.clone());

        if !self.middlewares.execute_pre_process(ctx.clone()).await? {
            return Ok(());
        }
        if self.handlers.is_suitable(ctx.clone()).await? {
            self.handlers.handle(ctx.clone()).await?;
        }
        self.middlewares.execute_post_process(ctx).await?;

        Ok(())
    }
}

pub trait PushHandler<NewHandler: Handler, OldHandler: Handler, M: Middleware> {
    fn push_handler(self, new: NewHandler) -> Dispatcher<Cons<OldHandler, NewHandler>, M>;
}

impl<NewHandler, OldHandler, M> PushHandler<NewHandler, OldHandler, M> for Dispatcher<OldHandler, M>
where
    OldHandler: Handler,
    NewHandler: Handler,
    M: Middleware,
{
    fn push_handler(self, new: NewHandler) -> Dispatcher<Cons<OldHandler, NewHandler>, M> {
        Dispatcher {
            handlers: self.handlers.cons(new),
            middlewares: self.middlewares,
            api_ctx: self.api_ctx,
        }
    }
}

pub trait PushMiddleware<NewMiddleware: Middleware, OldMiddleware: Middleware, H: Handler> {
    fn push_middleware(
        self,
        new: NewMiddleware,
    ) -> Dispatcher<H, Cons<OldMiddleware, NewMiddleware>>;
}

impl<NewMiddleware, OldMiddleware, H> PushMiddleware<NewMiddleware, OldMiddleware, H>
    for Dispatcher<H, OldMiddleware>
where
    OldMiddleware: Middleware,
    NewMiddleware: Middleware,
    H: Handler,
{
    fn push_middleware(
        self,
        new: NewMiddleware,
    ) -> Dispatcher<H, Cons<OldMiddleware, NewMiddleware>> {
        Dispatcher {
            handlers: self.handlers,
            middlewares: self.middlewares.cons(new),
            api_ctx: self.api_ctx,
        }
    }
}
