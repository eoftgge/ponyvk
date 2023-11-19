use std::future::Future;
use super::message::ShortCut;
use crate::context::Context;
use crate::errors::DispatchResult;
use ponyvk_types::params::messages::SendParams;

pub trait Answer {
    fn answer(&self, text: &str) -> impl Future<Output = DispatchResult<i64>> + Send;
}

impl Answer for Context {
    async fn answer(&self, text: &str) -> DispatchResult<i64> {
        let api_ctx = self.api_ctx();
        let params = SendParams {
            message: Some(text),
            peer_id: self.peer_id(),
            random_id: 0, // maybe implement GetRandomID for client?
        };
        Ok(api_ctx.api_request::<i64>("messages.send", params).await?)
    }
}
