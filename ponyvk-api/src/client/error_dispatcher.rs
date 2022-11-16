/*use crate::errors::{APIError, APIResult};
use crate::types::{responses::APIRequestError, FnErrorHandler};
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use crate::client::context::{APIRequestContext, SenderAPIRequest};

pub struct ErrorHandlerParams<S: SenderAPIRequest> {
    pub api_ctx: S,
    pub error: APIRequestError,
}

#[derive(Clone)]
pub struct ErrorDispatcher {
    default_handler_error: FnErrorHandler,
    handlers: HashMap<i32, FnErrorHandler>,
}

#[derive(PartialEq, Eq)]
pub enum ErrorHandlerResult {
    NoDefaultHandler,
    Return,
    NoReturn,
    None,
    APIResponse(Value),
}

impl From<i32> for ErrorHandlerResult {
    fn from(code: i32) -> Self {
        match code {
            1 | 6 | 14 => Self::NoReturn,
            _ => Self::Return,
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
            default_handler_error: Arc::new(|_| {
                Box::pin(async { Ok(ErrorHandlerResult::NoDefaultHandler) })
            }),
            handlers: HashMap::new(),
        }
    }

    pub fn set_default_error_handler<F>(
        &mut self,
        default_handler_error: fn(ErrorHandlerParams) -> F,
    ) where
        F: Future<Output = APIResult<ErrorHandlerResult>> + 'static + Send,
    {
        self.default_handler_error = Arc::new(move |err| Box::pin(default_handler_error(err)));
    }

    pub fn insert_error_handler<F>(
        &mut self,
        error_code: i32,
        error_handler: fn(ErrorHandlerParams) -> F,
    ) where
        F: Future<Output = APIResult<ErrorHandlerResult>> + 'static + Send,
    {
        self.handlers.insert(
            error_code,
            Arc::new(move |err| Box::pin(error_handler(err))),
        );
    }

    pub async fn process_error(
        &self,
        error: APIRequestError,
        api_ctx: impl SenderAPIRequest,
    ) -> APIResult<Value> {
        let params = ErrorHandlerParams {
            api_ctx,
            error: error.clone(),
        };
        let return_info = ErrorHandlerResult::from(error.error_code);
        let result = self.run_handler(params, &return_info).await?;

        if return_info == ErrorHandlerResult::Return {
            if result == ErrorHandlerResult::NoDefaultHandler || result == ErrorHandlerResult::None
            {
                return Err(APIError::APIRequest(error.clone()));
            } else if let ErrorHandlerResult::APIResponse(response) = result {
                return Ok(response);
            }
        }

        Err(APIError::APIRequest(error.clone()))
    }

    async fn run_handler(
        &self,
        params: ErrorHandlerParams,
        return_info: &ErrorHandlerResult,
    ) -> APIResult<ErrorHandlerResult> {
        if let Some(handler) = self.handlers.get(&params.error.error_code) {
            let result = (*handler)(params).await?;
            if return_info == &ErrorHandlerResult::Return {
                return Ok(result);
            }

            return Ok(ErrorHandlerResult::None);
        }
        (self.default_handler_error)(params).await
    }
}
*/
