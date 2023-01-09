#![feature(async_fn_in_trait)]
#![feature(iterator_try_collect)]
#![allow(incomplete_features)]

mod routers;

use ponyvk::addons::runners::tokio::TokioPolling;
use ponyvk::dispatch::prelude::*;
use ponyvk::http::extensions::reqwest::ReqwestHttpClient;
use ponyvk::prelude::API;
use ponyvk::updates::prelude::*;

#[tokio::main]
async fn main() {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHttpClient::new())
        .await
        .unwrap();
    let dp = Dispatcher::from(api_ctx)
        .push_handler(routers::answer::initialize())
        .push_handler(routers::select::initialize())
        .into_arc();

    let polling = TokioPolling::new(dp, 32);
    polling.run(lp).await;
}
