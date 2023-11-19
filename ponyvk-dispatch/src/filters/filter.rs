use crate::context::Context;
use crate::errors::HandlerResult;
use std::future::Future;

use super::ops::{AndFilter, NotFilter, OrFilter};

pub trait Filter: Send + Sync + 'static {
    fn check(&self, ctx: Context) -> impl Future<Output = HandlerResult<bool>> + Send;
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

impl Filter for () {
    async fn check(&self, _: Context) -> HandlerResult<bool> {
        Ok(true)
    }
}

impl<F, Fut> Filter for F
where
    F: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = HandlerResult<bool>> + Send,
{
    async fn check(&self, ctx: Context) -> HandlerResult<bool> {
        (*self)(ctx).await
    }
}
