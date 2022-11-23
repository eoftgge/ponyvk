#![feature(async_fn_in_trait)]
#![allow(incomplete_features)]

use std::sync::Arc;

use ponyvk::dispatch::errors::HandlerResult;
use ponyvk::dispatch::filters::builtins::texts::TextsFilter;
use ponyvk::dispatch::handlers::prelude::*;
use ponyvk::dispatch::middlewares::middleware::{Middleware, MiddlewarePreResult};
use ponyvk::dispatch::prelude::*;
use ponyvk::http::extensions::reqwest::ReqwestHttpClient;
use ponyvk::prelude::API;
use ponyvk::updates::prelude::*;

pub struct AnswerCallable(&'static str);

const PING_FILTER: TextsFilter<2> = TextsFilter::new(["/ping", "/пинг"]);
const LOLKEK_FILTER: TextsFilter<2> = TextsFilter::new(["lol", "kek"]);

impl Callable for AnswerCallable {
    async fn call(&self, ctx: Context) -> HandlerResult<()> {
        ctx.answer(self.0)
            .await?;
        Ok(())
    }
}

pub struct PrintMiddleware;

impl Middleware for PrintMiddleware {
    async fn execute_pre_process(&self, ctx: Context) -> MiddlewarePreResult {
        println!("{:?}", ctx.peer_id().unwrap());
        Ok(true)
    }
}

#[tokio::main]
async fn main() {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let mut lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHttpClient::new()).await.unwrap();
    let dp = Dispatcher::new(
        api_ctx,
        Route::new(AnswerCallable("pong!"), LOLKEK_FILTER),
        PrintMiddleware,
    )
        .push_handler(Route::new(AnswerCallable("lolkek"), PING_FILTER))
        .push_middleware(PrintMiddleware)
        .into_arc();

    let (sender, mut receiver) = tokio::sync::mpsc::channel(32);
    let sender = async move {
        loop {
            let raw_updates = lp.get_updates().await.unwrap();
            for raw_update in raw_updates {
                let _ = sender.send(raw_update).await;
            }
        }
    };

    tokio::spawn(sender);

    while let Some(raw_update) = receiver.recv().await {
        let dp = Arc::clone(&dp);
        tokio::spawn(async move {
            if let Err(err) = dp.process_event(raw_update).await {
                eprintln!("err: {}", err);
            }
        });
    }
}
