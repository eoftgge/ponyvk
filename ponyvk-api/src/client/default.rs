use super::context::RequestContext;
use super::sender::SenderRequest;
use super::traits::TraitAPIClient;
use crate::errors::APIResult;
use crate::types::{ArcSenderRequest, MethodName, MethodParams, MethodResponse};
use async_trait::async_trait;
use ponyvk_http::{
    prelude::{http_types, TraitHTTPClient},
    ArcHTTPClient,
};
use std::sync::Arc;

pub struct DefaultSenderRequest {
    pub(self) client: ArcHTTPClient,
}

#[async_trait]
impl SenderRequest for DefaultSenderRequest {
    async fn send(&self, name: MethodName, params: MethodParams) -> APIResult<MethodResponse> {
        let url = http_types::Url::parse(&format!("https://api.vk.com/method/{}", name))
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
    client: Arc<dyn TraitHTTPClient>,
    sender: Arc<dyn SenderRequest>,
}

impl DefaultAPIClient {
    pub fn new(http: impl TraitHTTPClient) -> Self {
        let client: ArcHTTPClient = Arc::new(http);
        Self {
            client: Arc::clone(&client),
            sender: Arc::new(DefaultSenderRequest {
                client: Arc::clone(&client),
            }),
        }
    }
}

impl TraitAPIClient for DefaultAPIClient {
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
