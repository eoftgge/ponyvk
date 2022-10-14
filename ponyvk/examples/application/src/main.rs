use async_trait::async_trait;

use ponyvk::addons::bots::prelude::BotLongPollExtension;
use ponyvk::addons::bots::registrar::prelude::{BaseHandlerImplement, ImplementHandlers};
use ponyvk::addons::bots::registrar::routers::handler::Router;
use ponyvk::core::context::prelude::*;
use ponyvk::core::context::Context;
use ponyvk::core::dispatcher::Dispatcher;
use ponyvk::core::errors::CoreResult;
use ponyvk::core::filters::builtins::TextFilter;
use ponyvk::core::filters::traits::TraitFilter;
use ponyvk::core::responses::response::HandlerResponse;
use ponyvk::prelude::API;
use ponyvk::updates::longpoll::bot::BotLongPoll;

pub struct PingHandler;

#[async_trait]
impl BaseHandlerImplement for PingHandler {
    fn filter(&self) -> Box<dyn TraitFilter> {
        TextFilter::new("/ping")
    }

    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        let ns = ctx.elapsed().as_nanos();
        ctx.answer(&*format!("PONG / {}ns", ns)).await?;
        HandlerResponse::OK
    }
}

pub struct TestHandler;

#[async_trait]
impl BaseHandlerImplement for TestHandler {
    fn filter(&self) -> Box<dyn TraitFilter> {
        TextFilter::new("/test")
    }

    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        ctx.api_ctx()
            .messages()
            .send()
            .message("xui")
            .peer_id(ctx.peer_id().unwrap())
            .random_id(0)
            .await?;

        HandlerResponse::OK
    }
}

#[tokio::main]
async fn main() -> CoreResult<()> {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let lp = BotLongPoll::new(api_ctx.clone(), group_id).await?;
    let mut implements = ImplementHandlers::new();
    implements.add_handler(PingHandler);
    implements.add_handler(TestHandler);

    let mut router = Router::new();
    let filter = TextFilter::new("/kek").to() | TextFilter::new("/lol").to();
    router.add_handler_like_fn(filter, |ctx| async move {
        ctx.api_ctx()
            .messages()
            .send()
            .peer_id(ctx.peer_id().unwrap())
            .random_id(0)
            .message("lolkek")
            .await?;
        HandlerResponse::OK
    });

    let mut dp = Dispatcher::new(api_ctx.clone());
    dp.add_handler(implements);
    dp.add_handler(router);

    let bot = BotLongPollExtension::new(dp, lp);

    println!("bot is running!");
    bot.run_polling().await;

    Ok(())
}
