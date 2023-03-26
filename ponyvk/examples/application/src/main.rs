#![feature(async_fn_in_trait)]
#![feature(iterator_try_collect)]
#![allow(incomplete_features)]

mod routers;

use ponyvk::addons::polling::tokio::TokioPolling;
use ponyvk::api::tokens::into::IntoToken;
use ponyvk::dispatch::prelude::*;
use ponyvk::http::extensions::reqwest::ReqwestHttpClient;
use ponyvk::prelude::API;
use ponyvk::updates::prelude::*;

#[tokio::main]
async fn main() {
    let token = std::env::var("BOT_TOKEN").unwrap();
    let group_id = 196120598; // cool
    let client = ReqwestHttpClient::new();
    let api = API::new(token.into_token(), client);
    let api_ctx = api.create_context();
    let lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHttpClient::new())
        .await
        .unwrap();
    let dp = Dispatcher::from(api_ctx)
        .push_handler(routers::answer::initialize())
        .push_handler(routers::select::initialize())
        .into_arc();
    let polling = TokioPolling::new(lp, dp, 64);
    polling.run_polling().await;
}
