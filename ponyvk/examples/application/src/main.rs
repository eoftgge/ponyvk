#![feature(async_fn_in_trait)]
#![feature(iterator_try_collect)]
#![allow(incomplete_features)]

use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use rand::seq::SliceRandom;
use ponyvk::addons::runners::tokio::TokioPolling;

use ponyvk::dispatch::errors::HandlerResult;
use ponyvk::dispatch::filters::builtins::startswith::StartsWithFilter;
use ponyvk::dispatch::filters::builtins::texts::TextsFilter;
use ponyvk::dispatch::handlers::prelude::*;
use ponyvk::dispatch::prelude::*;
use ponyvk::http::extensions::reqwest::ReqwestHttpClient;
use ponyvk::prelude::API;
use ponyvk::updates::prelude::*;

pub struct AnswerCallable(&'static str);

const PING_FILTER: TextsFilter<2> = TextsFilter::new(["/ping", "/пинг"]);
const LOLKEK_FILTER: TextsFilter<2> = TextsFilter::new(["/lol", "/kek"]);
const SELECT_FILTER: StartsWithFilter<2> = StartsWithFilter::new(["/select", "/выбери"]);

impl Callable for AnswerCallable {
    async fn call(&self, ctx: Context) -> HandlerResult<()> {
        ctx.answer(self.0)
            .await?;
        Ok(())
    }
}

pub struct SelectCallable;

pub struct NoneError;

impl Display for NoneError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "attribute is Option::None!")
    }
}

impl Debug for NoneError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Error for NoneError {}

impl Callable for SelectCallable {
    async fn call(&self, ctx: Context) -> HandlerResult<()> {
        let args = ctx.args_without_index(0)
            .ok_or(NoneError)?
            .split(|s| s == &"или" || s == &"or")
            .map(|x| x.join(" "))
            .filter(|x| !x.is_empty())
            .collect::<Vec<String>>();

        if args.len() == 1 {
            ctx.answer("Недостаточно аргументов..").await?;
            return Ok(())
        }

        match args.choose(&mut rand::rngs::OsRng::default()) {
            Some(x) => ctx.answer(&format!("Я выбираю: {}", x)).await?,
            None => ctx.answer("Недостаточно аргументов..").await?,
        };

        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let lp = BotLongPoll::new(api_ctx.clone(), group_id, ReqwestHttpClient::new()).await.unwrap();
    let dp = Dispatcher::new(
        api_ctx,
        Route::new(AnswerCallable("pong!"), PING_FILTER),
        (),
    )
        .push_handler(Route::new(AnswerCallable("lolkek"), LOLKEK_FILTER))
        .push_handler(Route::new(SelectCallable, SELECT_FILTER))
        .into_arc();

    let polling = TokioPolling::new(dp, 32);
    polling.run(lp).await;
}
