use crate::context::Context;
use crate::errors::CoreResult;
use crate::middlewares::manager::MiddlewareManager;
use crate::registrar::base_processor::ProcessorEvent;
use crate::responses::caster::ResponsesCasterManager;
use ponyvk_api::types::ArcAPIRequestContext;
use ponyvk_updates::Update;

pub struct Dispatcher {
    api_ctx: ArcAPIRequestContext,
    handlers: Vec<Box<dyn ProcessorEvent>>,
    middleware_manager: MiddlewareManager,
    responses_manager: ResponsesCasterManager,
}

impl Dispatcher {
    pub fn new(api_ctx: ArcAPIRequestContext) -> Self {
        Self {
            api_ctx,
            handlers: Vec::new(),
            middleware_manager: MiddlewareManager::new(),
            responses_manager: ResponsesCasterManager::new(),
        }
    }

    #[inline]
    pub fn middleware_manager(&self) -> &MiddlewareManager {
        &self.middleware_manager
    }

    #[inline]
    pub fn middleware_manager_mut(&mut self) -> &mut MiddlewareManager {
        &mut self.middleware_manager
    }

    #[inline]
    pub(self) fn responses_manager(&self) -> &ResponsesCasterManager {
        &self.responses_manager
    }

    #[inline]
    pub fn responses_manager_mut(&mut self) -> &mut ResponsesCasterManager {
        &mut self.responses_manager
    }

    #[inline]
    pub fn add_handler(&mut self, handler: impl ProcessorEvent) {
        self.handlers.push(Box::new(handler));
    }

    pub async fn process_event(&self, revent: Update) -> CoreResult<()> {
        let ctx = Context::new(revent, self.api_ctx.clone());

        if !self
            .middleware_manager()
            .execute_pre_process_event(ctx.clone())
            .await?
        {
            return Ok(());
        }
        for handler in &self.handlers {
            if handler.is_suitable(ctx.clone()).await? {
                let result = handler.process_event(ctx.clone()).await?;

                if !result.is_handler() {
                    continue;
                }

                self.responses_manager().cast(result, ctx.clone()).await?;

                self.middleware_manager()
                    .execute_post_process_event(ctx.clone())
                    .await?;

                return Ok(());
            }
        }

        self.middleware_manager()
            .execute_post_process_event(ctx)
            .await?;
        Ok(())
    }
}
