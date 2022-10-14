use crate::client::context::{RequestContext, ResultContext};
use crate::errors::{APIError, APIResult};
use crate::types::{responses::APIResponse, MethodResponse};
use options::APIOptions;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::from_value;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

pub mod error_dispatcher;
pub mod options;

#[derive(Clone)]
pub struct APIRequestContext {
    options: Arc<APIOptions>,
}

impl Debug for APIRequestContext {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(Self))
            .field("version", &self.options.version())
            .field("language", &self.options.language())
            .finish()
    }
}

impl APIRequestContext {
    pub fn new(options: APIOptions) -> Self {
        Self {
            options: Arc::new(options),
        }
    }

    #[inline]
    pub fn options(&self) -> &APIOptions {
        &*self.options
    }

    pub fn handle_response<Response>(&self, ctx: RequestContext) -> APIResult<APIResponse<Response>>
    where
        Response: DeserializeOwned + Debug,
    {
        let result: APIResponse<Response> = match ctx.result {
            ResultContext::UnhandledError(error) => return Err(error),
            ResultContext::HandledError(Some(error_data)) => {
                if error_data.get("error").is_none() || error_data.get("response").is_none() {
                    return Err(APIError::UnsuccessfulAPIRequest);
                }
                from_value(error_data)?
            }
            ResultContext::Success(response) => from_value(response)?,
            _ => panic!(".."),
        };
        Ok(result)
    }

    pub async fn api_request<Response: DeserializeOwned + Debug>(
        &self,
        name: impl Into<String>,
        params: impl Serialize,
    ) -> APIResult<Response> {
        let client = self.options.get_client();
        let token = self.options.get_token().await;
        let params = self.options.create_request_params(params, token)?;
        let mut ctx = client.create_request(name.into(), params);
        ctx.send_request().await?;

        match self.handle_response(ctx)? {
            APIResponse::Response(value) => Ok(value),
            APIResponse::Error(error) => {
                if let Ok(response) = self
                    .options()
                    .error_dispatcher()
                    .process_error(error.clone(), self.clone())
                    .await
                {
                    return Ok(from_value(response)?);
                }
                Err(APIError::APIRequest(error))
            }
            APIResponse::ExecuteErrors(_) => Err(APIError::from(
                "The API responded with neither a response nor an error!",
            )),
        }
    }

    pub async fn api_request_raw(
        &self,
        method_name: &'static str,
        params: serde_json::Value,
    ) -> APIResult<MethodResponse> {
        self.api_request(method_name, params).await
    }
}
