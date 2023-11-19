use crate::categories::messages::MethodsMessages;
use crate::client::options::APIOptions;
use crate::errors::{APIError, APIResult};
use crate::types::responses::APIResponse;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

#[derive(Clone)]
pub struct APIContext {
    options: Arc<APIOptions>,
}

impl Debug for APIContext {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("APIRequestContext")
            .field("version", &self.options.version())
            .field("language", &self.options.language())
            .finish()
    }
}

impl APIContext {
    pub fn new(options: APIOptions) -> Self {
        Self {
            options: Arc::new(options),
        }
    }

    #[inline]
    pub fn options(&self) -> &APIOptions {
        &self.options
    }

    #[inline]
    pub fn messages(&self) -> MethodsMessages {
        MethodsMessages::new(self.clone())
    }

    pub async fn api_request<Response: DeserializeOwned + Debug>(
        &self,
        method_name: &'static str,
        method_params: impl Serialize + Send,
    ) -> APIResult<Response> {
        let access_token = self.options.getter_token().get_token().await;
        let request = self
            .options
            .create_request(access_token, method_name, method_params)?;
        let response = self
            .options
            .sender_request()
            .send(request)
            .await?
            .body_json::<APIResponse<Response>>()
            .await?;

        match response {
            APIResponse::Response(value) => Ok(value),
            APIResponse::Error(error) => {
                if let Ok(response) = self
                    .options()
                    .error_dispatcher()
                    .process_error(error.clone(), self.clone())
                    .await
                {
                    return Ok(serde_json::from_value(response)?);
                }
                Err(APIError::APIRequest(error))
            }
            APIResponse::ExecuteErrors(_) => Err(APIError::from(
                "The API responded with neither a response nor an error!",
            )),
        }
    }
}
