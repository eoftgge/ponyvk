use async_trait::async_trait;
use ponyvk_core::context::Context;
use ponyvk_core::errors::CoreResult;
use ponyvk_core::filters::base::BaseFilter;
use ponyvk_core::filters::manager::FilterManager;
use ponyvk_core::registrar::base_handler::BaseHandler;
use ponyvk_core::responses::response::HandlerResponse;
use crate::bots::registrar::routers::base::BaseHandlerFn;

#[derive(Default)]
pub struct Router {
	filter_manager: FilterManager,
	handlers: Vec<(Vec<Box<dyn BaseFilter>>, Box<dyn BaseHandlerFn>)>,
}

impl Router {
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

	pub fn add_handler(&mut self, filters: Vec<Box<dyn BaseFilter>>, handler: impl BaseHandlerFn) {
		self.handlers.push((filters, Box::new(handler)));
	}
}

#[async_trait]
impl BaseHandler for Router {
	async fn process_event(&self, ctx: Context) -> CoreResult<HandlerResponse> {
		'handlers: for (filters, handler) in &self.handlers {
			for filter in filters {
				if !filter.check(ctx.clone()).await? {
					continue 'handlers;
				}
			}

			return handler.execute(ctx.clone()).await;
		}

		HandlerResponse::HANDLER_NOT_FOUND
	}

	async fn is_suitable(&self, ctx: Context) -> CoreResult<bool> {
		self.filter_manager().execute_filters(ctx).await
	}
}
