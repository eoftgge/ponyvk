use async_trait::async_trait;

use ponyvk::core::context::prelude::*;
use ponyvk::core::context::Context;
use ponyvk::core::dispatcher::{Dispatcher, PushHandler};
use ponyvk::core::errors::CoreResult;
use ponyvk::core::filters::builtins::TextFilter;
use ponyvk::core::filters::filter::Filter;
use ponyvk::core::handlers::handler::Handler;
use ponyvk::core::responses::response::HandlerResponse;
use ponyvk::http::extensions::reqwest::ReqwestHTTPClient;
use ponyvk::prelude::API;
use ponyvk::updates::longpoll::bot::BotLongPoll;

pub struct PingHandler;

#[async_trait]
impl Handler for PingHandler {
    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        let filter = TextFilter::new("/ping");
        filter.check(ctx).await
    }

    async fn handle(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        let ns = ctx.elapsed().as_nanos();
        ctx.answer(&*format!("pong: {}ns", ns)).await?;
        HandlerResponse::OK
    }
}

#[tokio::main]
async fn main() -> CoreResult<()> {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let mut lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHTTPClient::new()).await?;
    let dp = Dispatcher::new(api_ctx, (), ())
        .push_handler(PingHandler);

    while let Ok(updates) = lp.get_updates().await {
        for update in updates {
            dp.process_event(update).await?;
        }
    }

    Ok(())
}
