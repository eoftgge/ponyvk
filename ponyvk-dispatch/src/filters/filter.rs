use crate::context::Context;
use crate::errors::DispatchResult;
use async_trait::async_trait;
use std::future::Future;

use super::ops::{AndFilter, NotFilter, OrFilter};

#[async_trait]
pub trait Filter: Send + Sync + 'static {
    async fn check(&self, ctx: Context) -> DispatchResult<bool>;
}

pub trait OpsFilter<OldFilter: Filter, NewFilter: Filter> {
    fn or(self, new: NewFilter) -> OrFilter<OldFilter, NewFilter>;
    fn and(self, new: NewFilter) -> AndFilter<OldFilter, NewFilter>;
}

pub trait UnitFilter<OldFilter: Filter> {
    fn not(self) -> NotFilter<OldFilter>;
}

impl<OldFilter: Filter, NewFilter: Filter> OpsFilter<OldFilter, NewFilter> for OldFilter {
    fn or(self, new: NewFilter) -> OrFilter<OldFilter, NewFilter> {
        OrFilter(self, new)
    }

    fn and(self, new: NewFilter) -> AndFilter<OldFilter, NewFilter> {
        AndFilter(self, new)
    }
}

impl<OldFilter: Filter> UnitFilter<OldFilter> for OldFilter {
    fn not(self) -> NotFilter<OldFilter> {
        NotFilter(self)
    }
}

#[async_trait::async_trait]
impl<F, Fut> Filter for F
where
    F: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = DispatchResult<bool>> + Send,
{
    async fn check(&self, ctx: Context) -> DispatchResult<bool> {
        (*self)(ctx).await
    }
}
