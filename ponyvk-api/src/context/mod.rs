use crate::client::context::ResultState;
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

pub struct APIRequestContext {
    options: Arc<APIOptions>,
}

impl Debug for APIRequestContext {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "APIRequestContext {{ /* private fields */ }}")
    }
}

impl Clone for APIRequestContext {
    fn clone(&self) -> Self {
        Self {
            options: Arc::clone(&self.options)
        }
    }
}

impl APIRequestContext {
    pub fn new(options: APIOptions) -> Self {
        Self {
            options: Arc::new(options)
        }
    }

    #[inline]
    pub fn options(&self) -> &APIOptions {
        &*self.options
    }

    pub async fn api_request<Response: DeserializeOwned + Debug>(
        &self,
        method_name: impl Into<String>,
        form: impl Serialize,
    ) -> APIResult<Response> {
        let client = self.options().get_client();
        let token = self.options().get_token().await;
        let params = self.options().create_request_params(form, token)?;
        let mut ctx = client.create_request(method_name.into(), params);
        ctx.send_request().await?;

        let result: APIResponse<Response> = match ctx.result.state {
            ResultState::UnhandledError => return Err(ctx.result.error.expect("Strange..")),
            ResultState::HandledError => {
                let err = ctx.result.error_data.expect("Uhm..");
                if err.get("error").is_none() || err.get("response").is_none() {
                    return Err(APIError::UnsuccessfulAPIRequest);
                }
                from_value(err)?
            }
            ResultState::Nothing => unreachable!("Context isn't sent request.."),
            ResultState::Success => from_value(
                ctx.result
                    .data
                    .expect("Occurred error during get data from request.."),
            )?,
        };

        match result {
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
            _ => Err(APIError::from(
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
