pub mod api;
pub mod message;

pub mod prelude {
    pub use super::api::Answer;
    pub use super::message::{GetArgs, ShortCut};
}

use std::any::Any;
use ponyvk_api::context::APIRequestContext;
use ponyvk_updates::Update;
use ponyvk_utils::di::DependencyMap;
use std::fmt::Formatter;
use std::sync::Arc;

#[derive(Clone)]
pub struct Context {
    event: Arc<Update>, // TODO: support for user and bot
    di: DependencyMap,
    api_ctx: APIRequestContext,
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Context {{\n\traw: {:?}\n}}", self.event)
    }
}

impl Context {
    pub(crate) fn new(raw_event: Update, api_ctx: APIRequestContext, di: DependencyMap) -> Self {
        Self {
            api_ctx,
            di,
            event: Arc::new(raw_event),
        }
    }

    pub fn event(&self) -> Arc<Update> {
        Arc::clone(&self.event)
    }

    pub fn api_ctx(&self) -> &APIRequestContext {
        &self.api_ctx
    }

    pub fn data<T: Any + Send + Sync>(&self) -> Arc<T> {
        self.di.get::<T>()
    }
}
