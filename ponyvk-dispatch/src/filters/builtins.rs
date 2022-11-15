use crate::context::message::ShortCut;
use crate::context::Context;
use crate::errors::CoreResult;
use crate::filters::filter::Filter;
use async_trait::async_trait;

pub struct TextFilter {
    pub text: &'static str,
}

impl TextFilter {
    #[inline]
    pub fn new(text: &'static str) -> Self {
        Self { text }
    }
}

#[async_trait]
impl Filter for TextFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        Ok(ctx.text() == Some(self.text))
    }
}
