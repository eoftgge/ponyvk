use crate::context::Context;
use crate::errors::CoreResult;
use crate::handlers::handler::Handler;
use crate::middlewares::middleware::Middleware;
use ponyvk_api::context::APIRequestContext;
use ponyvk_updates::Update;
use ponyvk_utils::di::DependencyMap;
use crate::cons::{Cons, HCons};

pub struct Dispatcher<H: Handler, M: Middleware> {
    handlers: H,
    middlewares: M,
    api_ctx: APIRequestContext,
}

impl<H: Handler, M: Middleware> Dispatcher<H, M> {
    pub fn new(api_ctx: APIRequestContext, handlers: H, middlewares: M) -> Self {
        Self { api_ctx, handlers, middlewares }
    }

    pub async fn process_event(&self, revent: Update) -> CoreResult<()> {
        let ctx = Context::new(revent, self.api_ctx.clone(), DependencyMap::new());

        if !self.middlewares.execute_pre_process(ctx.clone()).await? {
            return Ok(())
        }

        self.handlers.handle(ctx.clone()).await?;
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
