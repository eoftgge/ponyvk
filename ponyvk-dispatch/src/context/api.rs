use super::message::ShortCut;
use crate::context::Context;
use crate::errors::DispatchResult;
use ponyvk_types::params::messages::MessagesSendParams;

pub trait Answer {
    async fn answer(&self, text: &str) -> DispatchResult<i64>;
}

impl Answer for Context {
    async fn answer(&self, text: &str) -> DispatchResult<i64> {
        let api_ctx = self.api_ctx();
        let params = MessagesSendParams {
            message: Some(text.into()),
            peer_id: self.peer_id(),
            random_id: 0, // maybe implement GetRandomID for client?
        };
        Ok(api_ctx.api_request::<i64>("messages.send", params).await?)
    }
}
