use crate::context::api::Answer;
use crate::context::Context;
use crate::errors::CoreResult;
use crate::responses::response::HandlerResponse;
use ponyvk_api::types::BoxFuture;
use std::any::TypeId;
use std::collections::HashMap;
use std::future::Future;

pub type ResponseCasterHandler = Box<
    dyn Fn(HandlerResponse, Context) -> BoxFuture<'static, CoreResult<()>> + 'static + Send + Sync,
>;

#[derive(Default)]
pub struct ResponsesCasterManager {
    handlers: HashMap<TypeId, ResponseCasterHandler>,
}

impl ResponsesCasterManager {
    pub fn new() -> Self {
        let mut caster = Self {
            handlers: HashMap::new(),
        };
        caster.add_handler(TypeId::of::<String>(), |result, ctx| async move {
            let text = result.get::<String>();
            ctx.answer(text).await?;
            Ok(())
        });
        caster
    }

    pub fn add_handler<T>(&mut self, type_id: TypeId, handler: fn(HandlerResponse, Context) -> T)
    where
        T: Future<Output = CoreResult<()>> + 'static + Send,
    {
        self.handlers.insert(
            type_id,
            Box::new(move |result, ctx| Box::pin(handler(result, ctx))),
        );
    }

    pub async fn cast(&self, response: HandlerResponse, ctx: Context) -> CoreResult<()> {
        if let Some(handler) = self.handlers.get(&response.type_id()) {
            (**handler)(response, ctx).await?;
        }

        Ok(())
    }
}
