use crate::context::Context;
use crate::errors::CoreResult;
use crate::filters::traits::TraitFilter;

#[derive(Default)]
pub struct FilterManager {
    filters: Vec<Box<dyn TraitFilter>>,
}

impl FilterManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_box_dyn_filter(&mut self, filter: Box<dyn TraitFilter>) {
        self.filters.push(filter);
    }

    pub fn add_filter(&mut self, filter: impl TraitFilter) {
        self.filters.push(Box::new(filter));
    }

    pub async fn execute_filters(&self, ctx: Context) -> CoreResult<bool> {
        for filter in &self.filters {
            if !filter.check(ctx.clone()).await? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}
