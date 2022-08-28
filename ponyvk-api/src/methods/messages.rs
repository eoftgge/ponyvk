use crate::context::APIRequestContext;

pub struct MethodsMessages {
    api_ctx: APIRequestContext,
}

#[derive(serde::Serialize, Default)]
pub struct MessagesSendParams {
    random_id: i64,
    peer_id: i64,
    message: String,
}

impl MessagesSendParams {
    pub fn random_id(mut self, value: i64) -> Self {
        self.random_id = value;
        self
    }

    pub fn peer_id(mut self, value: i64) -> Self {
        self.peer_id = value;
        self
    }

    pub fn message(mut self, message: String) -> Self {
        self.message = message;
        self
    }
}

pub struct MessagesSend {
    pub(crate) params: MessagesSendParams,
}

impl MethodsMessages {
    pub fn new(api_ctx: APIRequestContext) -> Self {
        Self { api_ctx }
    }
}
