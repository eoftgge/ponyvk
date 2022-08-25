use crate::context::Context;
use crate::middlewares::base::{BaseMiddleware, MiddlewarePostResult, MiddlewarePreResult};

#[derive(Default)]
pub struct MiddlewareManager {
    middlewares: Vec<Box<dyn BaseMiddleware>>,
}

impl MiddlewareManager {
    pub fn new() -> Self {
        Self {
            middlewares: Vec::new(),
        }
    }

    pub fn add_middleware(&mut self, middleware: impl BaseMiddleware) {
        self.middlewares.push(Box::new(middleware));
    }

    pub async fn execute_pre_process_event(&self, ctx: Context) -> MiddlewarePreResult {
        for middleware in &self.middlewares {
            if !middleware.execute_pre_process(ctx.clone()).await? {
                return Ok(false);
            }
        }

        Ok(true)
    }

    pub async fn execute_post_process_event(&self, ctx: Context) -> MiddlewarePostResult {
        for middleware in &self.middlewares {
            middleware.execute_post_process(ctx.clone()).await?;
        }
        Ok(())
    }
}
