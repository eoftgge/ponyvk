use crate::context::message::ShortCut;
use crate::context::Context;
use crate::errors::CoreResult;
use crate::filters::traits::TraitFilter;
use async_trait::async_trait;

pub struct TextFilter {
    pub text: String,
}

impl TextFilter {
    pub fn new(text: impl Into<String>) -> Box<Self> {
        Box::new(Self { text: text.into() })
    }

    pub fn to(self) -> Box<dyn TraitFilter> {
        Box::new(self)
    }
}

#[async_trait]
impl TraitFilter for TextFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        let text = ctx.text().unwrap();
        Ok(text == self.text)
    }
}
