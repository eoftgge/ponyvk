use super::filter::Filter;
use crate::{context::Context, prelude::DispatchResult};

pub struct OrFilter<First: Filter, Second: Filter>(pub(crate) First, pub(crate) Second);

#[async_trait::async_trait]
impl<First: Filter, Second: Filter> Filter for OrFilter<First, Second> {
    async fn check(&self, ctx: Context) -> DispatchResult<bool> {
        Ok(self.0.check(ctx.clone()).await? || self.1.check(ctx).await?)
    }
}

pub struct AndFilter<First: Filter, Second: Filter>(pub(crate) First, pub(crate) Second);

#[async_trait::async_trait]
impl<First: Filter, Second: Filter> Filter for AndFilter<First, Second> {
    async fn check(&self, ctx: Context) -> DispatchResult<bool> {
        Ok(self.0.check(ctx.clone()).await? && self.1.check(ctx).await?)
    }
}

pub struct NotFilter<F: Filter>(pub(crate) F);

#[async_trait::async_trait]
impl<F: Filter> Filter for NotFilter<F> {
    async fn check(&self, ctx: Context) -> DispatchResult<bool> {
        self.0.check(ctx).await.map(|x| !x)
    }
}
