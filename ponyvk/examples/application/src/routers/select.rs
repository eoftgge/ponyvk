use ponyvk::dispatch::context::api::Answer;
use ponyvk::dispatch::context::message::GetArgs;
use ponyvk::dispatch::errors::HandlerResult;
use ponyvk::dispatch::filters::builtins::startswith::StartsWithFilter;
use ponyvk::dispatch::handlers::callable::Callable;
use ponyvk::dispatch::handlers::handler::Handler;
use ponyvk::dispatch::routers::{PushCallable, Router};
use ponyvk::prelude::Context;
use rand::prelude::SliceRandom;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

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
        let args = ctx
            .args_without_index(0)
            .ok_or(NoneError)?
            .split(|s| s == &"или" || s == &"or")
            .map(|x| x.join(" "))
            .filter(|x| !x.is_empty())
            .collect::<Vec<String>>();

        if args.len() == 1 {
            ctx.answer("Недостаточно аргументов..").await?;
            return Ok(());
        }

        match args.choose(&mut rand::rngs::OsRng::default()) {
            Some(x) => ctx.answer(&format!("Я выбираю: {}", x)).await?,
            None => ctx.answer("Недостаточно аргументов..").await?,
        };

        Ok(())
    }
}

pub fn initialize() -> impl Handler {
    Router::from_default_filter(()).push_callable(
        SelectCallable,
        StartsWithFilter::new(["/choose", "/select", "/выбери"]),
    )
}
