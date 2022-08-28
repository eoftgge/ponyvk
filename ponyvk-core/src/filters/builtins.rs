use crate::context::message::ShortCut;
use crate::context::Context;
use crate::errors::CoreResult;
use crate::filters::base::BaseFilter;
use async_trait::async_trait;

pub struct TextFilter {
    pub text: String,
}

#[async_trait]
impl BaseFilter for TextFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        let text = ctx.text().unwrap();
        Ok(text == self.text)
    }
}
