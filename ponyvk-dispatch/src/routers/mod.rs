use crate::cons::{Cons, HCons};
use crate::context::Context;
use crate::errors::HandlerResult;
use crate::filters::filter::Filter;
use crate::handlers::callable::Callable;
use crate::handlers::handler::{Handler, Route};
use std::ops::ControlFlow;

pub struct Router<H: Handler, F: Filter> {
    handler: H,
    default_filter: F,
}

impl<H: Handler, F: Filter> Router<H, F> {
    pub fn new(handler: H, default_filter: F) -> Self {
        Self {
            handler,
            default_filter,
        }
    }
}

impl Router<(), ()> {
    pub fn empty() -> Self {
        Self::new((), ())
    }
}

impl<H: Handler> Router<H, ()> {
    pub fn from_handler(handler: H) -> Self {
        Self::new(handler, ())
    }
}

impl<F: Filter> Router<(), F> {
    pub fn from_default_filter(filter: F) -> Self {
        Router::new((), filter)
    }
}

impl<H: Handler, F: Filter> Handler for Router<H, F> {
    async fn handle(&self, ctx: Context) -> HandlerResult<ControlFlow<()>> {
        if !self.default_filter.check(ctx.clone()).await? {
            return Ok(ControlFlow::Continue(()));
        }

        self.handler.handle(ctx).await
    }
}

pub trait PushHandler<H: Handler, NewH: Handler, F: Filter> {
    type Out;

    fn push_handler(self, handler: NewH) -> Self::Out;
}

impl<H, NewH, F> PushHandler<H, NewH, F> for Router<H, F>
where
    H: Handler,
    NewH: Handler,
    F: Filter,
{
    type Out = Router<Cons<H, NewH>, F>;

    fn push_handler(self, handler: NewH) -> Self::Out {
        Router {
            handler: self.handler.cons(handler),
            default_filter: self.default_filter,
        }
    }
}

pub trait PushCallable<C: Callable, F: Filter, DefaultF: Filter> {
    type Out;

    fn push_callable(self, callable: C, filter: F) -> Self::Out;
}

impl<H, C, F, DefaultF> PushCallable<C, F, DefaultF> for Router<H, DefaultF>
where
    H: Handler,
    C: Callable,
    F: Filter,
    DefaultF: Filter,
{
    type Out = Router<Route<C, F>, DefaultF>;

    fn push_callable(self, callable: C, filter: F) -> Self::Out {
        Router {
            handler: Route::new(callable, filter),
            default_filter: self.default_filter
        }
    }
}
