use crate::errors::{APIError, APIResult};
use crate::types::{responses::APIResponse};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::from_value;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;
use crate::client::options::APIOptions;
use crate::client::sender::SenderHttpRequest;
use crate::tokens::token::BaseGetToken;

#[derive(Clone)]
pub struct APIRequestContext<S: SenderHttpRequest, G: BaseGetToken> {
    options: Arc<APIOptions<S, G>>,
}

impl<S: SenderHttpRequest, G: BaseGetToken> Debug for APIRequestContext<S, G> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("APIRequestContext")
            .field("version", &self.options.version())
            .field("language", &self.options.language())
            .finish()
    }
}

impl<S: SenderHttpRequest, G: BaseGetToken> APIRequestContext<S, G> {
    pub fn new(options: APIOptions<S, G>) -> Self {
        Self {
            options: Arc::new(options),
        }
    }

    #[inline]
    pub fn options(&self) -> &APIOptions<S, G> {
        &*self.options
    }
}

#[async_trait::async_trait]
pub trait SenderAPIRequest: Send + Sync + 'static {
    async fn api_request<Response: DeserializeOwned + Debug>(
        &self,
        name: &'static str,
        params: impl Serialize + Send,
    ) -> APIResult<Response>;
}

#[async_trait::async_trait]
impl<S: SenderHttpRequest + Clone, G: BaseGetToken + Clone> SenderAPIRequest for APIRequestContext<S, G> {
    async fn api_request<Response: DeserializeOwned + Debug>(
        &self,
        name: &'static str,
        params: impl Serialize + Send
    ) -> APIResult<Response> {
        let token = self.options.token().get_token().await;
        let params = self.options.create_request_params(params, token)?;
        let response = self.options.sender()
            .send(name.into(), params)
            .await?;

        match from_value::<APIResponse<Response>>(response)? {
            APIResponse::Response(value) => Ok(value),
            APIResponse::Error(error) => {
                // if let Ok(response) = self
                //     .options()
                //     .error_dispatcher()
                //     .process_error(error.clone(), self.clone())
                //     .await
                // {
                //     return Ok(from_value(response)?);
                // }
                Err(APIError::APIRequest(error))
            }
            APIResponse::ExecuteErrors(_) => Err(APIError::from(
                "The API responded with neither a response nor an error!",
            )),
        }


    }
}
