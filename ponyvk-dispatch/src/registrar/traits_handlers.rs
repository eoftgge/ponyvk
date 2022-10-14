use crate::context::Context;
use crate::errors::CoreResult;
use crate::responses::response::HandlerResponse;

#[async_trait::async_trait]
pub trait TraitHandler: Send + Sync + 'static {
    async fn process_event(&self, ctx: Context) -> CoreResult<HandlerResponse>;
    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool>;
}
