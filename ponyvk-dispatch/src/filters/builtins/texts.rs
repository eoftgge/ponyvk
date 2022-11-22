use crate::context::message::ShortCut;
use crate::context::Context;
use crate::filters::filter::Filter;
use ponyvk_api::errors::HandlerResult;

pub struct TextsFilter<const N: usize> {
    pub texts: [&'static str; N],
}

impl<const N: usize> TextsFilter<N> {
    #[inline]
    pub const fn new(texts: [&'static str; N]) -> Self {
        Self { texts }
    }
}

impl<const N: usize> Filter for TextsFilter<N> {
    async fn check(&self, ctx: Context) -> HandlerResult<bool> {
        Ok(self.texts.contains(&ctx.text().unwrap()))
    }
}
