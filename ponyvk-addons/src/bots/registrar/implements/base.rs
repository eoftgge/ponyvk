use async_trait::async_trait;
use ponyvk_core::context::Context;
use ponyvk_core::errors::CoreResult;
use ponyvk_core::filters::traits::TraitFilter;
use ponyvk_core::responses::response::HandlerResponse;

#[async_trait]
pub trait BaseHandlerImplement: Send + Sync + 'static {
    fn filter(&self) -> Box<dyn TraitFilter>;
    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse>;

    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        if !self.filter().check(ctx.clone()).await? {
            return Ok(false);
        }
        Ok(true)
    }
}
