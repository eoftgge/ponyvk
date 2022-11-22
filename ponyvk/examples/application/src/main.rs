#![feature(async_fn_in_trait)]
#![allow(incomplete_features)]

use ponyvk::api::errors::HandlerResult;
use std::sync::Arc;

use ponyvk::dispatch::filters::builtins::texts::TextsFilter;
use ponyvk::dispatch::handlers::prelude::*;
use ponyvk::dispatch::prelude::*;
use ponyvk::http::extensions::reqwest::ReqwestHttpClient;
use ponyvk::prelude::API;
use ponyvk::updates::errors::UpdatesResult;
use ponyvk::updates::longpoll::bot::BotLongPoll;

pub struct PingCallable;

const PING_FILTER: TextsFilter<2> = TextsFilter::new(["/ping", "/пинг"]);

impl Callable for PingCallable {
    async fn call(&self, ctx: Context) -> HandlerResult<()> {
        ctx.answer(&format!("pong: {}ns", ctx.instant.elapsed().as_nanos()))
            .await?;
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
    let sender = async move {
        while let Ok(raw_updates) = lp.get_updates().await {
            for raw_update in raw_updates {
                let _ = sender.send(raw_update).await;
            }
        }
    };

    tokio::spawn(sender);

    while let Some(raw_update) = receiver.recv().await {
        let dp = Arc::clone(&dp);
        tokio::spawn(async move {
            let _ = dp.process_event(raw_update).await;
        });
    }

    Ok(())
}
