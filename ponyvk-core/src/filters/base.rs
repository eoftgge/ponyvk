use crate::context::Context;
use crate::errors::CoreResult;
use async_trait::async_trait;
use std::ops::{BitAnd, BitOr, Not};

#[async_trait]
pub trait BaseFilter: Send + Sync + 'static {
    async fn check(&self, ctx: Context) -> CoreResult<bool>;
}

// implements std::ops

/// commands_filter!() | text_startswith_filter!()
pub struct OrFilter {
    pub filters: Vec<Box<dyn BaseFilter>>,
}

#[async_trait]
impl BaseFilter for OrFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        for filter in self.filters.iter() {
            if filter.check(ctx.clone()).await? {
                return Ok(true);
            }
        }

        Ok(false)
    }
}

impl BitOr for Box<dyn BaseFilter> {
    type Output = Box<OrFilter>;

    fn bitor(self, rhs: Self) -> Self::Output {
        Box::new(OrFilter {
            filters: vec![self, rhs],
        })
    }
}

/// commands_filter!() & from_id_filter!()
pub struct AndFilter {
    pub filters: Vec<Box<dyn BaseFilter>>,
}

#[async_trait]
impl BaseFilter for AndFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        for filter in self.filters.iter() {
            if !filter.check(ctx.clone()).await? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

impl BitAnd for Box<dyn BaseFilter> {
    type Output = Box<AndFilter>;

    fn bitand(self, rhs: Self) -> Self::Output {
        Box::new(AndFilter {
            filters: vec![self, rhs],
        })
    }
}

/// !commands_filter!()
pub struct NotFilter {
    pub filter: Box<dyn BaseFilter>,
}

#[async_trait]
impl BaseFilter for NotFilter {
    async fn check(&self, ctx: Context) -> CoreResult<bool> {
        self.filter.check(ctx).await.map(|res| !res)
    }
}

impl Not for Box<dyn BaseFilter> {
    type Output = Box<NotFilter>;

    fn not(self) -> Self::Output {
        Box::new(NotFilter { filter: self })
    }
}
