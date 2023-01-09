pub mod api;
pub mod message;

pub mod prelude {
    pub use super::api::Answer as _;
    pub use super::message::{GetArgs as _, ShortCut as _};
    pub use crate::context::Context;
}

use ponyvk_api::client::context::APIContext;
use ponyvk_updates::longpoll::responses::LongPollUpdate;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Context {
    // TODO: maybe add generic parameter (like Context<Message>)
    // TODO: maybe add DI for Context (like context.get_data::<API>())
    update: Arc<LongPollUpdate>, // TODO: support for user and bot
    api_ctx: APIContext,
}

impl Context {
    #[inline]
    pub fn new(raw_event: LongPollUpdate, api_ctx: APIContext) -> Self {
        Self {
            api_ctx,
            update: Arc::new(raw_event),
        }
    }

    #[inline]
    pub fn update(&self) -> Arc<LongPollUpdate> {
        Arc::clone(&self.update) // TODO: maybe implement std::ops::deref for event?
    }

    #[inline]
    pub fn api_ctx(&self) -> &APIContext {
        &self.api_ctx
    }
}
