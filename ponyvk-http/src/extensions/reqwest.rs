use crate::prelude::*;
use async_trait::async_trait;
use ponyvk_utils::from::AsyncTryFrom;
use reqwest::Client;
use std::str::FromStr;
use crate::http::SenderHttpClient;

#[derive(Clone, Default)]
pub struct ReqwestHTTPClient {
    client: Client,
}

impl From<Client> for ReqwestHTTPClient {
    fn from(client: Client) -> Self {
        Self { client }
    }
}

impl ReqwestHTTPClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }
}

#[async_trait]
impl SenderHttpClient for ReqwestHTTPClient {
    async fn send(&self, request: http_types::Request) -> HTTPResult<http_types::Response> {
        let request = reqwest::Request::try_from_async(NewTypeRequest(request)).await?;
        let response = self
            .client
            .execute(request)
            .await
            .map_err(http_types::Error::from)?;

        http_types::Response::try_from_async(NewTypeResponse(response)).await
    }
}

pub struct NewTypeRequest(http_types::Request);

#[async_trait]
impl AsyncTryFrom<NewTypeRequest> for reqwest::Request {
    type Error = HttpError;

    async fn try_from_async(value: NewTypeRequest) -> Result<Self, Self::Error> {
        let mut value = value.0;

        let method = reqwest::Method::from_str(value.method().as_ref())
            .map_err(|_| HttpError::InvalidMethod)?;
        let url = reqwest::Url::from_str(value.url().as_str()).map_err(|_| HttpError::ParseUrl)?;
        let mut request = reqwest::Request::new(method, url);
        let headers = request.headers_mut();

        for (header_name, header_value) in value.iter() {
            headers.append(
                reqwest::header::HeaderName::from_str(header_name.as_str()).unwrap(),
                reqwest::header::HeaderValue::from_str(header_value.as_str()).unwrap(),
            );
        }

        *request.body_mut() = Some(reqwest::Body::from(value.body_bytes().await?));

        Ok(request)
    }
}

pub struct NewTypeResponse(reqwest::Response);

#[async_trait]
impl AsyncTryFrom<NewTypeResponse> for http_types::Response {
    type Error = HttpError;

    async fn try_from_async(value: NewTypeResponse) -> Result<Self, Self::Error> {
        let value = value.0;
        let mut response = http_types::Response::new(value.status().as_u16());
        response.set_version(Some(http_types::Version::Http1_1));

        for (header_name, header_value) in value.headers() {
            response.append_header(
                header_name.as_str(),
                http_types::headers::HeaderValue::from_str(header_value.to_str().unwrap()).unwrap(),
            );
        }

        response.set_body(value.text().await.map_err(http_types::Error::from)?);

        Ok(response)
    }
}
