use super::base::BaseAPIClient;
use super::context::RequestContext;
use super::sender::SenderRequest;
use crate::errors::APIResult;
use crate::types::{ArcSenderRequest, MethodName, MethodParams, MethodResponse};
use async_trait::async_trait;
use ponyvk_http::{
    prelude::{http_types, BaseHTTPClient},
    ArcHTTPClient,
};
use std::sync::Arc;

pub struct DefaultSendRequest {
    pub(self) client: ArcHTTPClient,
}

#[async_trait]
impl SenderRequest for DefaultSendRequest {
    async fn send(&self, name: MethodName, params: MethodParams) -> APIResult<MethodResponse> {
        let url = http_types::Url::parse(&*format!("https://api.vk.com/method/{}", name))
            .expect("Method name is strange...");
        let mut request = http_types::Request::post(url);
        request.set_body(http_types::Body::from_form(&params)?);
        Ok(self
            .client
            .send(request)
            .await?
            .body_json::<MethodResponse>()
            .await?)
    }
}

#[derive(Clone)]
pub struct DefaultAPIClient {
    client: ArcHTTPClient,
    sender: ArcSenderRequest,
}

impl DefaultAPIClient {
    pub fn new(http: impl BaseHTTPClient) -> Self {
        let client: ArcHTTPClient = Arc::new(http);
        Self {
            client: Arc::clone(&client),
            sender: Arc::new(DefaultSendRequest {
                client: Arc::clone(&client),
            }),
        }
    }
}

impl BaseAPIClient for DefaultAPIClient {
    fn http_client(&self) -> ArcHTTPClient {
        Arc::clone(&self.client)
    }

    fn sender_request(&self) -> ArcSenderRequest {
        Arc::clone(&self.sender)
    }

    fn create_request(
        &self,
        method_name: MethodName,
        method_params: MethodParams,
    ) -> RequestContext {
        RequestContext::new(
            method_name,
            method_params,
            self.sender_request(),
            Vec::new(),
        )
    }
}
