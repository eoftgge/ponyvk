use crate::context::message::ShortCut;
use crate::context::Context;
use crate::errors::CoreResult;
use crate::filters::base::BaseFilter;
use async_trait::async_trait;

pub struct TextFilter {
    pub text: String,
}

impl TextFilter {
    pub fn new(text: impl Into<String>) -> Box<Self> {
        Box::new(Self {
            text: text.into()
        })
    }
}

#[async_trait]
impl BaseFilter for TextFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        let text = ctx.text().unwrap();
        Ok(text == self.text)
    }
}
