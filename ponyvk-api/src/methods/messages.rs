use crate::context::APIRequestContext;

pub struct MethodsMessages {
    pub api_ctx: APIRequestContext,
}

impl MethodsMessages {
    pub fn new(api_ctx: APIRequestContext) -> Self {
        Self { api_ctx }
    }
}
