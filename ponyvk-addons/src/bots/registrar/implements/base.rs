use async_trait::async_trait;
use ponyvk_core::context::Context;
use ponyvk_core::errors::CoreResult;
use ponyvk_core::filters::base::BaseFilter;
use ponyvk_core::responses::response::HandlerResponse;

#[async_trait]
pub trait BaseHandlerImplement: Send + Sync + 'static {
    fn filters(&self) -> Vec<Box<dyn BaseFilter>>;
    async fn execute(&self, ctx: Context) -> CoreResult<HandlerResponse>;

    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        for filter in self.filters() {
            if !filter.check(ctx.clone()).await? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
