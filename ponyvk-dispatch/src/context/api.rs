use super::message::ShortCut;
use crate::context::Context;
use crate::errors::CoreResult;
use async_trait::async_trait;
use ponyvk_types::params::messages::MessagesSendParams;

#[async_trait]
pub trait Answer {
    async fn answer(&self, text: &str) -> CoreResult<i64>;
}

#[async_trait]
impl Answer for Context {
    async fn answer(&self, text: &str) -> CoreResult<i64> {
        let api_ctx = self.api_ctx();
        let params = MessagesSendParams {
            message: Some(text.into()),
            peer_id: self.peer_id(),
            random_id: 0, // maybe implement GetRandomID for context?
        };
        Ok(api_ctx.api_request::<i64>("messages.send", params).await?)
    }
}
