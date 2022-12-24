use std::ops::ControlFlow;
use crate::context::Context;
use crate::errors::HandlerResult;
use crate::filters::filter::Filter;
use crate::handlers::handler::Handler;

pub struct Router<H: Handler, F: Filter> {
    handler: H,
    default_filter: F
}

impl<H: Handler, F: Filter> Handler for Router<H, F> {
    async fn handle(&self, ctx: Context) -> HandlerResult<ControlFlow<()>> {
        if self.default_filter.check(ctx.clone()) {
            return Ok(ControlFlow::Continue(()))
        }

        self.handler.handle(ctx).await
    }
}
