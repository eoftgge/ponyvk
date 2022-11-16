use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use async_trait::async_trait;

use ponyvk::core::context::prelude::*;
use ponyvk::core::context::Context;
use ponyvk::core::dispatcher::{Dispatcher, ProcessEvent};
use ponyvk::core::errors::CoreResult;
use ponyvk::core::filters::builtins::TextFilter;
use ponyvk::core::filters::filter::Filter;
use ponyvk::core::handlers::handler::Handler;
use ponyvk::http::extensions::reqwest::ReqwestHTTPClient;
use ponyvk::prelude::API;
use ponyvk::updates::longpoll::bot::BotLongPoll;

pub struct PingHandler {
    c: AtomicBool,
}

const PING_FILTER: TextFilter<2> = TextFilter::new([
    "/ping",
    "/пинг"
]);

#[async_trait]
impl Handler for PingHandler {
    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        PING_FILTER.check(ctx).await
    }

    async fn handle(&self, ctx: Context) -> CoreResult<()> {
        let ns = ctx.elapsed().as_nanos();
        if !self.c.load(Ordering::Relaxed) {
            self.c.store(true, Ordering::Relaxed);
            tokio::time::sleep(Duration::from_secs(2)).await;
            ctx.answer("pong!").await?;
            return Ok(())
        }
        ctx.answer(&*format!("pong: {}ns", ns)).await?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> CoreResult<()> {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let mut lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHTTPClient::new()).await?;
    let dp = Dispatcher::new(
        api_ctx,
        PingHandler {
            c: AtomicBool::new(false),
        },
        (),
    )
        .into_arc();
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
