pub mod api;
pub mod message;

pub mod prelude {
    pub use super::api::Answer;
    pub use super::message::{GetArgs, ShortCut};
}

use ponyvk_api::context::APIRequestContext;
use ponyvk_updates::Update;
use ponyvk_utils::di::DependencyMap;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Context {
    event: Arc<Update>, // TODO: support for user and bot
    dependency: Arc<DependencyMap>,
    api_ctx: APIRequestContext,
    data: HashMap<&'static str, String>,
    instant: Instant,
}

impl Context {
    #[inline]
    pub fn new(
        instant: Instant,
        raw_event: Update,
        api_ctx: APIRequestContext,
        dependency: DependencyMap,
    ) -> Self {
        Self {
            api_ctx,
            instant,
            data: HashMap::new(),
            dependency: Arc::new(dependency),
            event: Arc::new(raw_event),
        }
    }

    #[inline]
    pub fn elapsed(&self) -> Duration {
        self.instant.elapsed()
    }

    #[inline]
    pub fn event(&self) -> Arc<Update> {
        Arc::clone(&self.event)
    }

    #[inline]
    pub fn api_ctx(&self) -> &APIRequestContext {
        &self.api_ctx
    }

    #[inline]
    pub fn insert_value(&mut self, key: &'static str, value: impl Into<String>) -> Option<String> {
        self.data.insert(key, value.into())
    }

    #[inline]
    pub fn get_value(&self, key: &'static str) -> Option<String> {
        self.data.get(key).cloned()
    }

    #[inline]
    pub fn get_dependency<T: Any + Send + Sync>(&self) -> Arc<T> {
        self.dependency.get::<T>()
    }
}
