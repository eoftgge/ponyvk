use crate::context::message::ShortCut;
use crate::context::Context;
use crate::errors::DispatchResult;
use crate::filters::filter::Filter;
use async_trait::async_trait;

pub struct TextFilter<const N: usize> {
    pub texts: [&'static str; N],
}

impl<const N: usize> TextFilter<N> {
    #[inline]
    pub const fn new(texts: [&'static str; N]) -> Self {
        Self { texts }
    }
}

#[async_trait]
impl<const N: usize> Filter for TextFilter<N> {
    async fn check(&self, ctx: Context) -> DispatchResult<bool> {
        Ok(self.texts.contains(&ctx.text().unwrap()))
    }
}
