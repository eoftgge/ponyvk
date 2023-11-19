use crate::context::message::ShortCut;
use crate::context::Context;
use crate::errors::HandlerResult;
use crate::filters::filter::Filter;

pub struct StartsWithFilter<const N: usize> {
    texts: [&'static str; N],
}

impl From<&'static str> for StartsWithFilter<1> {
    fn from(value: &'static str) -> Self {
        Self { texts: [value] }
    }
}

impl<const N: usize> StartsWithFilter<N> {
    pub const fn new(texts: [&'static str; N]) -> Self {
        Self { texts }
    }
}

impl<const N: usize> Filter for StartsWithFilter<N> {
    async fn check(&self, ctx: Context) -> HandlerResult<bool> {
        let Some(text) = ctx.text() else {
            return Ok(false);
        };
        for c_text in self.texts {
            if text.starts_with(c_text) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
