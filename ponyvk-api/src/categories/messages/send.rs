use crate::client::context::APIContext;
use crate::impl_into_future;
use crate::types::payload::Payload;
use serde::Serialize;

#[derive(Serialize, Default)]
pub struct MessagesSendBuilder {
    message: Option<String>,
    random_id: i64,
    peer_id: i64,

    #[serde(skip)]
    api_ctx: Option<APIContext>,
}

impl MessagesSendBuilder {
    pub fn new(api_ctx: APIContext) -> Self {
        Self {
            api_ctx: Some(api_ctx),
            ..Default::default()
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
}

impl Payload for MessagesSendBuilder {
    type Output = i64;
    const NAME: &'static str = "messages.send";
}

impl_into_future!(impl MessagesSendBuilder);
