use crate::context::APIContext;
use crate::errors::{APIError, APIResult};
use crate::types::responses::APIResponseError;
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;

#[async_trait::async_trait]
pub trait ErrorHandler: Send + Sync + 'static {
    async fn handle(
        self: Arc<Self>,
        api_ctx: APIContext,
        error: APIResponseError,
    ) -> APIResult<ErrorHandlerResult>;
}

#[async_trait::async_trait]
impl<F, Fut> ErrorHandler for F
where
    F: Fn(APIContext, APIResponseError) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = APIResult<ErrorHandlerResult>> + Send + Sync + 'static,
{
    async fn handle(
        self: Arc<Self>,
        api_ctx: APIContext,
        error: APIResponseError,
    ) -> APIResult<ErrorHandlerResult> {
        (self)(api_ctx, error).await
    }
}

#[async_trait::async_trait]
impl ErrorHandler for () {
    async fn handle(
        self: Arc<Self>,
        _: APIContext,
        _: APIResponseError,
    ) -> APIResult<ErrorHandlerResult> {
        Ok(ErrorHandlerResult::None)
    }
}

#[derive(Clone)]
pub struct ErrorDispatcher {
    default_handler_error: Arc<dyn ErrorHandler>,
    handlers: HashMap<i32, Arc<dyn ErrorHandler>>,
}

#[derive(PartialEq, Eq)]
pub enum ErrorHandlerResult {
    None,
    APIResponse(Value),
}

#[derive(PartialEq, Eq)]
pub enum ErrorHandlerReturn {
    Yes,
    No,
}

impl From<i32> for ErrorHandlerReturn {
    fn from(code: i32) -> Self {
        match code {
            1 | 6 | 14 => Self::No,
            _ => Self::Yes,
        }
    }
}

impl Default for ErrorDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl ErrorDispatcher {
    pub fn new() -> Self {
        Self {
            default_handler_error: Arc::new(()),
            handlers: HashMap::new(),
        }
    }

    pub fn set_default_error_handler(&mut self, default_error_handler: impl ErrorHandler) {
        self.default_handler_error = Arc::new(default_error_handler);
    }

    pub fn insert_error_handler(&mut self, error_code: i32, error_handler: impl ErrorHandler) {
        self.handlers.insert(error_code, Arc::new(error_handler));
    }

    pub async fn process_error(
        &self,
        error: APIResponseError,
        api_ctx: APIContext,
    ) -> APIResult<Value> {
        let error_code = error.error_code;
        let return_info = ErrorHandlerReturn::from(error_code);
        let result = self
            .run_handler(api_ctx, error.clone(), &return_info)
            .await?;

        match return_info {
            ErrorHandlerReturn::Yes => match result {
                ErrorHandlerResult::None => Err(APIError::APIRequest(error.clone())),
                ErrorHandlerResult::APIResponse(response) => Ok(response),
            },
            ErrorHandlerReturn::No => Err(APIError::APIRequest(error.clone())),
        }
    }

    async fn run_handler(
        &self,
        api_ctx: APIContext,
        error: APIResponseError,
        return_info: &ErrorHandlerReturn,
    ) -> APIResult<ErrorHandlerResult> {
        if let Some(handler) = self.handlers.get(&error.error_code) {
            let result = Arc::clone(handler).handle(api_ctx, error).await?;
            if let ErrorHandlerReturn::Yes = return_info {
                return Ok(result);
            }

            return Ok(ErrorHandlerResult::None);
        }
        Arc::clone(&self.default_handler_error)
            .handle(api_ctx, error)
            .await
    }
}
