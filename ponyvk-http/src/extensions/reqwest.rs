use crate::prelude::*;
use async_trait::async_trait;
use ponyvk_utils::from::AsyncTryFrom;
use reqwest::Client;
use std::str::FromStr;

#[derive(Clone, Default)]
pub struct ReqwestHTTPClient {
    client: Client,
}

impl BaseHTTPError for reqwest::Error {
    fn status(&self) -> http_types::StatusCode {
        match self.status() {
            Some(reqwest::StatusCode::OK) => http_types::StatusCode::Ok,
            Some(reqwest::StatusCode::BAD_GATEWAY) => http_types::StatusCode::BadGateway,
            Some(reqwest::StatusCode::BAD_REQUEST) => http_types::StatusCode::BadRequest,
            Some(reqwest::StatusCode::NOT_FOUND) => http_types::StatusCode::NotFound,
            _ => http_types::StatusCode::NotImplemented,
        }
    }

    fn msg(&self) -> String {
        self.to_string()
    }
}

impl ReqwestHTTPClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub fn from(client: Client) -> Self {
        Self { client }
    }
}

#[async_trait]
impl BaseHTTPClient for ReqwestHTTPClient {
    async fn send(&self, request: http_types::Request) -> HTTPResult<http_types::Response> {
        let request = reqwest::Request::try_from_async(NewTypeRequest(request)).await?;
        let response = self.client.execute(request).await?;

        http_types::Response::try_from_async(NewTypeResponse(response)).await
    }
}

pub struct NewTypeRequest(http_types::Request);

#[async_trait]
impl AsyncTryFrom<NewTypeRequest> for reqwest::Request {
    type Error = HTTPError;

    async fn try_from_async(value: NewTypeRequest) -> Result<Self, Self::Error> {
        let mut from_req = value.0;

        let method = reqwest::Method::from_str(&*from_req.method().to_string())
            .map_err(|_| HTTPError::InvalidMethod)?;
        let url =
            reqwest::Url::from_str(from_req.url().as_str()).map_err(|_| HTTPError::ParseUrl)?;
        let mut to_req = reqwest::Request::new(method, url);
        let headers = to_req.headers_mut();

        for (name, value) in from_req.iter() {
            headers.append(
                reqwest::header::HeaderName::try_from(name.as_str())
                    .expect("Parsing in headers is failed"),
                reqwest::header::HeaderValue::from_str(value.as_str())
                    .expect("Parsing in headers is failed"),
            );
        }

        *to_req.body_mut() = Some(reqwest::Body::from(from_req.body_string().await?));

        Ok(to_req)
    }
}

pub struct NewTypeResponse(reqwest::Response);

#[async_trait]
impl AsyncTryFrom<NewTypeResponse> for http_types::Response {
    type Error = HTTPError;

    async fn try_from_async(value: NewTypeResponse) -> Result<Self, Self::Error> {
        let from_res = value.0;
        let mut to_res = http_types::Response::new(from_res.status().as_u16());

        for (name, value) in from_res.headers() {
            to_res.append_header(
                http_types::headers::HeaderName::from(name.as_str()),
                unsafe {
                    // SAFETY: bytes to bytes converting
                    http_types::headers::HeaderValue::from_bytes_unchecked(
                        value.as_bytes().to_vec(),
                    )
                },
            );
        }

        to_res.set_version(Some(http_types::Version::Http1_1));
        to_res.set_body(http_types::Body::from_bytes(
            from_res.bytes().await?.to_vec(),
        ));

        Ok(to_res)
    }
}
