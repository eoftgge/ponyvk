pub mod send;

use crate::categories::prelude::send::MessagesSendBuilder;
use crate::client::context::APIContext;

pub trait Messages {
    fn send(&self) -> MessagesSendBuilder;
}

pub struct MethodsMessages {
    api_ctx: APIContext,
}

impl MethodsMessages {
    pub fn new(api_ctx: APIContext) -> Self {
        Self { api_ctx }
    }
}

impl Messages for MethodsMessages {
    fn send(&self) -> MessagesSendBuilder {
        MessagesSendBuilder::new(self.api_ctx.clone())
    }
}
