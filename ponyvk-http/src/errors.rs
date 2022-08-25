use async_trait::async_trait;
use http_types::StatusCode;
use thiserror::Error;

#[async_trait]
pub trait BaseHTTPError: Send + Sync + std::error::Error {
    fn status(&self) -> StatusCode;
    fn msg(&self) -> String;
}

#[derive(Error, Debug)]
pub enum HTTPError {
    #[error("Invalid Method")]
    InvalidMethod,
    #[error("Error during parse url")]
    ParseUrl,
    #[error("Error during parse content type")]
    ParseContentType,
    #[error("Error during parse status code")]
    ParseStatusCode,
    #[error("Error from `http-types`")]
    InvalidType(http_types::Error),
    #[error("{0}")]
    Custom(Box<dyn BaseHTTPError>),
}

impl From<http_types::Error> for HTTPError {
    fn from(err: http_types::Error) -> Self {
        Self::InvalidType(err)
    }
}

impl<T: BaseHTTPError + 'static> From<T> for HTTPError {
    fn from(err: T) -> Self {
        Self::Custom(Box::new(err))
    }
}

pub type HTTPResult<T, E = HTTPError> = Result<T, E>;
