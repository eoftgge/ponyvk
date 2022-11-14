pub mod api;
pub mod message;

pub mod prelude {
    pub use super::api::Answer;
    pub use super::message::{GetArgs, ShortCut};
}

use ponyvk_api::context::APIRequestContext;
use ponyvk_updates::Update;
use ponyvk_utils::di::DependencyMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Context { // TODO: maybe add generic parameter (like Context<Message>)
    event: Arc<Update>, // TODO: support for user and bot
    api_ctx: APIRequestContext,
    instant: Instant
}

impl Context {
    #[inline]
    pub fn new(raw_event: Update, api_ctx: APIRequestContext, _: DependencyMap) -> Self {
        Self {
            api_ctx,
            instant: Instant::now(),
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
}
