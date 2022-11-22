pub mod api;
pub mod message;

pub mod prelude {
    pub use super::api::Answer as _;
    pub use super::message::{GetArgs as _, ShortCut as _};
    pub use crate::context::Context;
}

use ponyvk_api::client::context::APIContext;
use ponyvk_updates::Update;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct Context {
    // TODO: maybe add generic parameter (like Context<Message>)
    event: Arc<Update>, // TODO: support for user and bot
    api_ctx: APIContext,
    pub instant: Instant,
}

impl Context {
    #[inline]
    pub fn new(raw_event: Update, api_ctx: APIContext) -> Self {
        Self {
            api_ctx,
            event: Arc::new(raw_event),
            instant: Instant::now(),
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
