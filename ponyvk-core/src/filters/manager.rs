use std::sync::Arc;
use crate::errors::CoreResult;
use crate::filters::base::BaseFilter;

#[derive(Default)]
pub struct FilterManager {
    filters: Vec<Box<dyn BaseFilter>>,
}

impl FilterManager {
    pub fn new() -> Self {
        Self {
            filters: Vec::new(),
        }
    }

    pub fn add_box_dyn_filter(&mut self, filter: Box<dyn BaseFilter>) {
        self.filters.push(filter);
    }

    pub fn add_filter(&mut self, filter: impl BaseFilter) {
        self.filters.push(Box::new(filter));
    }

    pub async fn execute_filters(&self, ctx: DefaultContext) -> CoreResult<bool> {
        for filter in &self.filters {
            if !filter.check(Arc::clone(&ctx)).await? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}