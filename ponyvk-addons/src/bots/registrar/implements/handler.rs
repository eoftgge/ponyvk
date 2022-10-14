use crate::bots::registrar::implements::base::BaseHandlerImplement;
use async_trait::async_trait;
use ponyvk_core::context::Context;
use ponyvk_core::errors::CoreResult;
use ponyvk_core::filters::manager::FilterManager;
use ponyvk_core::registrar::traits_handlers::TraitHandler;
use ponyvk_core::responses::response::HandlerResponse;

pub struct ImplementHandlers {
    filter_manager: FilterManager,
    handlers: Vec<Box<dyn BaseHandlerImplement>>,
}

impl Default for ImplementHandlers {
    fn default() -> Self {
        Self::new()
    }
}

impl ImplementHandlers {
    pub fn new() -> Self {
        Self {
            filter_manager: FilterManager::new(),
            handlers: Vec::new(),
        }
    }

    pub fn filter_manager(&self) -> &FilterManager {
        &self.filter_manager
    }

    pub fn filter_manager_mut(&mut self) -> &mut FilterManager {
        &mut self.filter_manager
    }

    pub fn add_handler(&mut self, handler: impl BaseHandlerImplement) {
        self.handlers.push(Box::new(handler));
    }
}

#[async_trait]
impl TraitHandler for ImplementHandlers {
    async fn process_event(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        for handler in &self.handlers {
            if !handler.is_suitable(ctx.clone()).await? {
                continue;
            }
            return handler.execute(ctx.clone()).await;
        }

        HandlerResponse::HANDLER_NOT_FOUND
    }

    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        self.filter_manager.execute_filters(ctx).await
    }
}
