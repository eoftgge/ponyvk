use crate::prelude::*;
use async_trait::async_trait;
use ponyvk_utils::async_utils::AsyncTryFrom;
use std::convert::TryInto;
use std::str::FromStr;
use surf::{Client, Config};

#[derive(Clone, Default)]
pub struct SurfHttpClient {
    client: Client,
}

impl SurfHttpClient {
    pub fn new() -> Self {
        Self {
            client: Config::new().try_into().unwrap(),
        }
    }

    pub fn from(client: Client) -> Self {
        Self { client }
    }
}

#[async_trait]
impl SenderHttpClient for SurfHttpClient {
    async fn send(&self, request: http_types::Request) -> HttpResult<http_types::Response> {
        let request = surf::Request::try_from_async(NewTypeRequest(request)).await?;
        let response = self.client.send(request).await?;

        http_types::Response::try_from_async(NewTypeResponse(response)).await
    }
}

pub struct NewTypeRequest(http_types::Request);

#[async_trait]
impl AsyncTryFrom<NewTypeRequest> for surf::Request {
    type Error = HttpError;

    async fn try_from_async(value: NewTypeRequest) -> Result<Self, Self::Error> {
        let mut value = value.0;
        let method = surf::http::Method::from_str(&*value.method().to_string())
            .map_err(|_| HttpError::InvalidMethod)?;
        let url =
            surf::Url::from_str(&*value.url().to_string()).map_err(|_| HttpError::ParseUrl)?;

        let mut builder = surf::RequestBuilder::new(method, url);

        for (name, value) in value.iter() {
            builder = builder.header(name.as_str(), value.as_str());
        }

        Ok(builder.body(value.body_string().await?).build())
    }
}

pub struct NewTypeResponse(surf::Response);

#[async_trait]
impl AsyncTryFrom<NewTypeResponse> for http_types::Response {
    type Error = HttpError;

    async fn try_from_async(value: NewTypeResponse) -> Result<Self, Self::Error> {
        let mut value = value.0;
        let mut response = http_types::Response::new(value.status() as u16);

        for (name, values) in value.iter() {
            response.append_header(name.as_str(), values.as_str())
        }

        response.set_version(Some(http_types::Version::Http1_1));
        response.set_body(http_types::Body::from_bytes(
            value.body_bytes().await.map_err(http_types::Error::from)?,
        ));

        Ok(response)
    }
}
