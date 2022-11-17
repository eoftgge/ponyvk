use async_trait::async_trait;
use std::sync::Arc;

use ponyvk::dispatch::context::prelude::*;
use ponyvk::dispatch::context::Context;
use ponyvk::dispatch::dispatcher::{Dispatcher, ProcessEvent};
use ponyvk::dispatch::errors::DispatchResult;
use ponyvk::dispatch::filters::builtins::TextFilter;

use ponyvk::dispatch::handlers::callable::Callable;
use ponyvk::dispatch::handlers::handler::Route;
use ponyvk::http::extensions::reqwest::ReqwestHttpClient;
use ponyvk::prelude::API;
use ponyvk::updates::errors::UpdatesResult;
use ponyvk::updates::longpoll::bot::BotLongPoll;

pub struct PingCallable;

const PING_FILTER: TextFilter<2> = TextFilter::new(["/ping", "/пинг"]);

#[async_trait]
impl Callable for PingCallable {
    async fn call(&self, ctx: Context) -> DispatchResult<()> {
        ctx.answer("pong").await?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> UpdatesResult<()> {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let mut lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHttpClient::new()).await?;
    let dp = Dispatcher::new(api_ctx, Route::new(PingCallable, PING_FILTER), ()).into_arc();

    let (sender, mut receiver) = tokio::sync::mpsc::channel(32);

    tokio::spawn(async move {
        while let Ok(updates) = lp.get_updates().await {
            for raw_update in updates {
                let _ = sender.send(raw_update).await;
            }
        }
    });

    while let Some(raw_update) = receiver.recv().await {
        let dp = Arc::clone(&dp);
        tokio::spawn(async move {
            if let Err(err) = dp.process_event(raw_update).await {
                eprintln!("{}", err);
            }
        });
    }

    Ok(())
}
