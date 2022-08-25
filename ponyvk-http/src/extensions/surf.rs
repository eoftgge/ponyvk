use crate::prelude::*;
use async_trait::async_trait;
use ponyvk_utils::from::AsyncTryFrom;
use std::convert::TryInto;
use std::str::FromStr;
use surf::{Client, Config, Response};

#[derive(Clone, Default)]
pub struct SurfHTTPClient {
    client: Client,
}

impl SurfHTTPClient {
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
impl BaseHTTPClient for SurfHTTPClient {
    async fn send(&self, request: http_types::Request) -> HTTPResult<http_types::Response> {
        let request = surf::Request::try_from_async(NewTypeRequest(request)).await?;
        let response = self.client.send(request).await?;

        http_types::Response::try_from_async(NewTypeResponse(response)).await
    }
}

pub struct NewTypeRequest(http_types::Request);

#[async_trait]
impl AsyncTryFrom<NewTypeRequest> for surf::Request {
    type Error = HTTPError;

    async fn try_from_async(value: NewTypeRequest) -> Result<Self, Self::Error> {
        let mut from_req = value.0;
        let method = surf::http::Method::from_str(&*from_req.method().to_string())
            .map_err(|_| HTTPError::InvalidMethod)?;
        let url =
            surf::Url::from_str(&*from_req.url().to_string()).map_err(|_| HTTPError::ParseUrl)?;

        let mut builder = surf::RequestBuilder::new(method, url);

        for (name, value) in from_req.iter() {
            builder = builder.header(name.as_str(), value.as_str());
        }

        Ok(builder.body(from_req.body_string().await?).build())
    }
}

pub struct NewTypeResponse(surf::Response);

#[async_trait]
impl AsyncTryFrom<NewTypeResponse> for http_types::Response {
    type Error = HTTPError;

    async fn try_from_async(value: NewTypeResponse) -> Result<Self, Self::Error> {
        let mut from_res = value.0;
        let mut to_res = http_types::Response::new(
            from_res
                .status()
                .to_string()
                .parse::<u16>()
                .map_err(|_| HTTPError::ParseStatusCode)?,
        );

        for (name, values) in from_res.iter() {
            to_res.append_header(name.as_str(), values.as_str())
        }

        to_res.set_version(Some(http_types::Version::Http1_1));
        to_res.set_body(http_types::Body::from_bytes(from_res.body_bytes().await?));

        Ok(to_res)
    }
}
