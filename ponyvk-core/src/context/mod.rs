pub mod api;
pub mod message;

pub mod prelude {}

use ponyvk_api::context::APIRequestContext;
use ponyvk_updates::Update;
use std::fmt::Formatter;
use std::sync::Arc;

pub struct Context {
    event: Arc<Update>, // TODO: support for user and bot
    api_ctx: Arc<APIRequestContext>,
}

impl Clone for Context {
    // TODO: maybe change to derive(Clone)
    fn clone(&self) -> Self {
        Self {
            event: Arc::clone(&self.event),
            api_ctx: Arc::clone(&self.api_ctx),
        }
    }
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Context {{\n\traw: {:?}\n}}", self.event)
    }
}

impl Context {
    pub(crate) fn new(raw_event: Update, api_ctx: Arc<APIRequestContext>) -> Self {
        Self {
            api_ctx,
            event: Arc::new(raw_event),
        }
    }

    pub fn event(&self) -> Arc<Update> {
        Arc::clone(&self.event)
    }

    pub fn api_ctx(&self) -> Arc<APIRequestContext> {
        Arc::clone(&self.api_ctx)
    }
}
