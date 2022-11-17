pub mod api;
pub mod message;

pub mod prelude {
    pub use super::api::Answer;
    pub use super::message::{GetArgs, ShortCut};
}

use ponyvk_api::context::APIContext;
use ponyvk_updates::Update;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Context {
    // TODO: maybe add generic parameter (like Context<Message>)
    event: Arc<Update>, // TODO: support for user and bot
    api_ctx: APIContext,
}

impl Context {
    #[inline]
    pub fn new(raw_event: Update, api_ctx: APIContext) -> Self {
        Self {
            api_ctx,
            event: Arc::new(raw_event),
        }
    }

    #[inline]
    pub fn event(&self) -> Arc<Update> {
        Arc::clone(&self.event) // TODO: maybe implement std::ops::deref for event?
    }

    #[inline]
    pub fn api_ctx(&self) -> &APIContext {
        &self.api_ctx
    }
}
