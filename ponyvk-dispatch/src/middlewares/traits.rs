use crate::context::Context;
use crate::errors::CoreResult;
use async_trait::async_trait;

pub type MiddlewarePostResult = CoreResult<()>;
pub type MiddlewarePreResult = CoreResult<bool>;

#[async_trait]
pub trait TraitMiddleware: Send + Sync + 'static {
    async fn execute_pre_process(&self, _: Context) -> MiddlewarePreResult {
        Ok(true)
    }

    async fn execute_post_process(&self, _: Context) -> MiddlewarePostResult {
        Ok(())
    }
}
