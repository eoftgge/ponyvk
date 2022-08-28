use async_trait::async_trait;

use ponyvk::addons::bots::prelude::BotLongPollExtension;
use ponyvk::addons::bots::registrar::prelude::{BaseHandlerImplement, ImplementHandlers};
use ponyvk::core::context::prelude::*;
use ponyvk::core::context::Context;
use ponyvk::core::dispatcher::Dispatcher;
use ponyvk::core::errors::CoreResult;
use ponyvk::core::filters::base::BaseFilter;
use ponyvk::core::filters::builtins::TextFilter;
use ponyvk::core::responses::response::HandlerResponse;
use ponyvk::prelude::API;
use ponyvk::updates::longpoll::bot::BotLongPoll;

pub struct TestHandler;

#[async_trait]
impl BaseHandlerImplement for TestHandler {
    fn filters(&self) -> Vec<Box<dyn BaseFilter>> {
        vec![Box::new(TextFilter {
            text: "!пинг".into(),
        })]
    }

    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        let text = ctx.data::<String>();
        ctx.answer(&**text).await?;
        HandlerResponse::ok()
    }
}

#[tokio::main]
async fn main() -> CoreResult<()> {
    let group_id = 196120598; // cool
    let api = API::from(env!("BOT_TOKEN"));
    let api_ctx = api.create_context();
    let lp = BotLongPoll::new(api_ctx.clone(), group_id).await?;
    let mut implements = ImplementHandlers::new();
    implements.add_handler(TestHandler);

    let mut dp = Dispatcher::new(api_ctx.clone());
    dp.add_handler(implements);
    dp.di_mut().insert("fag".to_string());

    let bot = BotLongPollExtension::new(dp, lp);
    bot.run_polling().await;

    Ok(())
}
