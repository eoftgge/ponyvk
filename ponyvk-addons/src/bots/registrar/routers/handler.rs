use crate::bots::registrar::routers::base::BaseHandlerFn;
use async_trait::async_trait;
use ponyvk_core::context::Context;
use ponyvk_core::errors::CoreResult;
use ponyvk_core::filters::manager::FilterManager;
use ponyvk_core::filters::traits::TraitFilter;
use ponyvk_core::registrar::traits_handlers::TraitHandler;
use ponyvk_core::responses::response::HandlerResponse;

type FilterAndHandler = (Box<dyn TraitFilter>, Box<dyn BaseHandlerFn>);

#[derive(Default)]
pub struct Router {
    filter_manager: FilterManager,
    handlers: Vec<FilterAndHandler>,
}

impl Router {
    pub fn new() -> Self {
        Self {
            filter_manager: FilterManager::new(),
            handlers: Vec::new(),
        }
    }

    #[inline]
    pub fn filter_manager(&self) -> &FilterManager {
        &self.filter_manager
    }

    #[inline]
    pub fn filter_manager_mut(&mut self) -> &mut FilterManager {
        &mut self.filter_manager
    }

    #[inline]
    pub fn add_handler(&mut self, filter: Box<dyn TraitFilter>, handler: impl BaseHandlerFn) {
        self.handlers.push((filter, Box::new(handler)));
    }

    #[inline]
    pub fn add_handler_like_fn<T, F>(&mut self, filter: Box<dyn TraitFilter>, handler: T)
    where
        T: Fn(Context) -> F + Send + Sync + 'static,
        F: std::future::Future<Output = CoreResult<HandlerResponse>> + Send + 'static,
    {
        self.handlers.push((filter, Box::new(handler)))
    }
}

#[async_trait]
impl TraitHandler for Router {
    async fn process_event(&self, ctx: Context) -> CoreResult<HandlerResponse> {
        for (filter, handler) in &self.handlers {
            if !filter.check(ctx.clone()).await? {
                continue;
            }

            return handler.execute(ctx.clone()).await;
        }

        HandlerResponse::HANDLER_NOT_FOUND
    }

    async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
        self.filter_manager().execute_filters(ctx).await
    }
}
