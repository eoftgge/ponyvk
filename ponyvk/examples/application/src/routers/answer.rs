use std::time::Duration;
use ponyvk::dispatch::context::api::Answer;
use ponyvk::dispatch::errors::HandlerResult;
use ponyvk::dispatch::filters::builtins::startswith::StartsWithFilter;
use ponyvk::dispatch::handlers::callable::Callable;
use ponyvk::dispatch::handlers::prelude::Handler;
use ponyvk::dispatch::routers::{PushCallable, Router};
use ponyvk::prelude::Context;

pub struct AnswerCallable(&'static str);

impl Callable for AnswerCallable {
    async fn call(&self, ctx: Context) -> HandlerResult<()> {
        ctx.answer("отсчет от 3").await?;
        tokio::time::sleep(Duration::from_secs(3)).await;
        ctx.answer(self.0).await?;
        Ok(())
    }
}

pub fn initialize() -> impl Handler {
    Router::empty().push_callable(
        AnswerCallable("pong!"),
        StartsWithFilter::new(["/ping", "/пинг"]),
    )
}
