/*use crate::context::APIRequestContext;
use crate::errors::APIResult;
use serde::Serialize;
use std::future::Future;
use std::pin::Pin;

#[derive(Serialize)]
pub struct MessagesSendBuilder {
    message: Option<String>,
    random_id: i64,
    peer_id: i64,

    #[serde(skip)]
    api_ctx: APIRequestContext,
}

impl MessagesSendBuilder {
    pub fn new(api_ctx: APIRequestContext) -> Self {
        Self {
            api_ctx,
            message: None,
            random_id: 0,
            peer_id: 0,
        }
    }

    pub fn peer_id(mut self, value: i64) -> Self {
        self.peer_id = value;
        self
    }

    pub fn random_id(mut self, value: i64) -> Self {
        self.random_id = value;
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub async fn send(self) -> MessagesSendOutput {
        let api_ctx = self.api_ctx.clone();
        api_ctx.api_request("messages.send", self).await
    }
}

pub type MessagesSendOutput = APIResult<i64>;
pub type MessagesSendFuture = Pin<Box<dyn Future<Output = MessagesSendOutput> + Send + 'static>>;

impl std::future::IntoFuture for MessagesSendBuilder {
    type Output = MessagesSendOutput;
    type IntoFuture = MessagesSendFuture;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

pub struct MethodsMessages {
    api_ctx: APIRequestContext,
}

impl MethodsMessages {
    pub fn new(api_ctx: APIRequestContext) -> Self {
        Self { api_ctx }
    }

    pub fn send(&self) -> MessagesSendBuilder {
        MessagesSendBuilder::new(self.api_ctx.clone())
    }
}
*/