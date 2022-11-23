use crate::cons::{Cons, HCons};
use crate::context::Context;
use crate::errors::HandlerResult;
use crate::handlers::handler::Handler;
use crate::middlewares::middleware::Middleware;
use ponyvk_api::client::context::APIContext;
use std::sync::Arc;
use ponyvk_updates::longpoll::responses::LongPollUpdate;

pub struct Dispatcher<H: Handler, M: Middleware> {
    handlers: H,
    middlewares: M,
    api_ctx: APIContext,
}

impl<H: Handler, M: Middleware> Dispatcher<H, M> {
    // todo: builder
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

pub trait ProcessEvent: Send + Sync {
    async fn process_event(&self, update: LongPollUpdate) -> HandlerResult<()>;
}

impl<H: Handler, M: Middleware> ProcessEvent for Dispatcher<H, M> {
    async fn process_event(&self, update: LongPollUpdate) -> HandlerResult<()> {
        let ctx = Context::new(update, self.api_ctx.clone());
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
    type Out = Dispatcher<Cons<OldHandler, NewHandler>, M>;

    fn push_handler(self, new: NewHandler) -> Self::Out;
}

impl<NewHandler, OldHandler, M> PushHandler<NewHandler, OldHandler, M> for Dispatcher<OldHandler, M>
where
    OldHandler: Handler,
    NewHandler: Handler,
    M: Middleware,
{
    fn push_handler(self, new: NewHandler) -> Self::Out {
        Dispatcher {
            handlers: self.handlers.cons(new),
            ..self
        }
    }
}

pub trait PushMiddleware<NewMiddleware: Middleware, OldMiddleware: Middleware, H: Handler> {
    type Out = Dispatcher<H, Cons<OldMiddleware, NewMiddleware>>;

    fn push_middleware(self, new: NewMiddleware) -> Self::Out;
}

impl<NewMiddleware, OldMiddleware, H> PushMiddleware<NewMiddleware, OldMiddleware, H>
    for Dispatcher<H, OldMiddleware>
where
    OldMiddleware: Middleware,
    NewMiddleware: Middleware,
    H: Handler,
{
    fn push_middleware(self, new: NewMiddleware) -> Self::Out {
        Dispatcher {
            middlewares: self.middlewares.cons(new),
            ..self
        }
    }
}
