use serde::Serialize;
use ponyvk_http::http::SenderHttpClient;
use ponyvk_http::prelude::http_types;
use crate::errors::APIResult;

use serde_json::Value;

#[async_trait::async_trait]
pub trait SenderHttpRequest: Send + Sync + 'static {
    async fn send(&self, name: String, params: impl Serialize + Send) -> APIResult<Value>;
}

#[derive(Clone)]
pub struct DefaultSenderRequest<Http: SenderHttpClient> {
    pub(self) client: Http,
}

impl<Http: SenderHttpClient> DefaultSenderRequest<Http> {
    pub fn new(client: Http) -> Self {
        Self {
            client
        }
    }
}

#[async_trait::async_trait]
impl<Http: SenderHttpClient> SenderHttpRequest for DefaultSenderRequest<Http> {
    async fn send(&self, name: String, params: impl Serialize + Send) -> APIResult<Value> {
        let url = http_types::Url::parse(&format!("https://api.vk.com/method/{}", name))
            .expect("Method name is strange...");
        let mut request = http_types::Request::post(url);
        request.set_body(http_types::Body::from_form(&params)?);
        Ok(self
            .client
            .send(request)
            .await?
            .body_json()
            .await?)
    }
}