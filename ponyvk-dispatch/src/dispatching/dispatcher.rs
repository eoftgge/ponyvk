use crate::cons::{Cons, HCons};
use crate::context::Context;
use crate::errors::HandlerResult;
use crate::handlers::handler::Handler;
use crate::middlewares::middleware::Middleware;
use ponyvk_api::client::context::APIContext;
use ponyvk_http::http::SenderHttpClient;
use ponyvk_updates::longpoll::responses::LongPollUpdate;
use ponyvk_updates::prelude::BotLongPoll;
use std::sync::Arc;

pub trait ProcessEvent: Send + Sync + 'static {
    async fn process_event(&self, update: LongPollUpdate) -> HandlerResult<()>;
}

pub trait PushHandler<NewH: Handler, OldH: Handler, M: Middleware> {
    type Out = Dispatcher<Cons<OldH, NewH>, M>;

    fn push_handler(self, new: NewH) -> Self::Out;
}

pub trait PushMiddleware<NewM: Middleware, OldM: Middleware, H: Handler> {
    type Out = Dispatcher<H, Cons<OldM, NewM>>;

    fn push_middleware(self, new: NewM) -> Self::Out;
}

pub struct Dispatcher<H: Handler, M: Middleware> {
    handlers: H,
    middlewares: M,
    api_ctx: APIContext,
}

impl<H: Handler, M: Middleware> ProcessEvent for Dispatcher<H, M> {
    async fn process_event(&self, update: LongPollUpdate) -> HandlerResult<()> {
        let ctx = Context::new(update, self.api_ctx.clone());
        if !self.middlewares.execute_pre_process(ctx.clone()).await? {
            return Ok(());
        }
        self.handlers.handle(ctx.clone()).await?;
        self.middlewares.execute_post_process(ctx).await?;

        Ok(())
    }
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

    pub async fn run_polling<T: SenderHttpClient>(
        self: Arc<Self>,
        mut _lp: BotLongPoll<T>,
    ) -> HandlerResult<()> {
        Ok(())
    }
}

impl From<APIContext> for Dispatcher<(), ()> {
    fn from(api_ctx: APIContext) -> Self {
        Self {
            api_ctx,
            handlers: (),
            middlewares: (),
        }
    }
}

impl<NewH, OldH, M> PushHandler<NewH, OldH, M> for Dispatcher<OldH, M>
    where
        OldH: Handler,
        NewH: Handler,
        M: Middleware,
{
    fn push_handler(self, new: NewH) -> Self::Out {
        Dispatcher {
            handlers: self.handlers.cons(new),
            ..self
        }
    }
}

impl<NewM, OldM, H> PushMiddleware<NewM, OldM, H>
for Dispatcher<H, OldM>
    where
        OldM: Middleware,
        NewM: Middleware,
        H: Handler,
{
    fn push_middleware(self, new: NewM) -> Self::Out {
        Dispatcher {
            middlewares: self.middlewares.cons(new),
            ..self
        }
    }
}
