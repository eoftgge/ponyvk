use crate::context::Context;
use crate::errors::CoreResult;
use async_trait::async_trait;
use std::ops::{BitAnd, BitOr, Not};

#[async_trait]
pub trait TraitFilter: Send + Sync + 'static {
    async fn check(&self, ctx: Context) -> CoreResult<bool>;
}

// implements std::ops

/// commands_filter!() | text_startswith_filter!()
pub struct OrFilter {
    first: Box<dyn TraitFilter>,
    last: Box<dyn TraitFilter>,
}

#[async_trait]
impl TraitFilter for OrFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        Ok(self.first.check(ctx.clone()).await? || self.last.check(ctx).await?)
    }
}

impl BitOr for Box<dyn TraitFilter> {
    type Output = Box<OrFilter>;

    fn bitor(self, rhs: Self) -> Self::Output {
        Box::new(OrFilter {
            first: self,
            last: rhs,
        })
    }
}

/// commands_filter!() & from_id_filter!()
pub struct AndFilter {
    first: Box<dyn TraitFilter>,
    last: Box<dyn TraitFilter>,
}

#[async_trait]
impl TraitFilter for AndFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        Ok(self.first.check(ctx.clone()).await? && self.last.check(ctx).await?)
    }
}

impl BitAnd for Box<dyn TraitFilter> {
    type Output = Box<AndFilter>;

    fn bitand(self, rhs: Self) -> Self::Output {
        Box::new(AndFilter {
            first: self,
            last: rhs,
        })
    }
}

/// !commands_filter!()
pub struct NotFilter {
    pub filter: Box<dyn TraitFilter>,
}

#[async_trait]
impl TraitFilter for NotFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        self.filter.check(ctx).await.map(|res| !res)
    }
}

impl Not for Box<dyn TraitFilter> {
    type Output = Box<NotFilter>;

    fn not(self) -> Self::Output {
        Box::new(NotFilter { filter: self })
    }
}
