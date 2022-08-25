
use crate::types::bot_events::BaseBotEvent;
use std::fmt::Formatter;
use std::sync::Arc;
use ponyvk_api::types::ArcAPIRequestContext;

pub struct Context {
    event: Arc<BaseBotEvent>,
    api_ctx: Arc<APIOptionsRequestContext>,
}

impl Clone for Context { // TODO: maybe change to derive(Clone)
    fn clone(&self) -> Self {
        Self {
            event: Arc::clone(&self.event),
            api_ctx: Arc::clone(&self.api_ctx)
        }
    }
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Context \{\n\traw: {:?}\n\}", self.event)
    }
}

impl Context {
    pub fn new(revent: BaseBotEvent, api_ctx: ArcAPIRequestContext) -> Self {
        Self {
            api_ctx,
            event: Arc::new(revent),
        }
    }

    pub fn event(&self) -> Arc<BaseBotEvent> {
        Arc::clone(&self.event)
    }

    pub fn api_ctx(&self) -> Arc<APIOptionsRequestContext> {
        Arc::clone(&self.api_ctx)
    }
}