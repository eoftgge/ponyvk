use crate::types::responses::APIRequestError;
use ponyvk_http::prelude::{http_types::Error as HTError, HTTPError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum APIError {
    #[error("{0}")]
    HTTP(#[from] HTTPError),
    #[error("Error during de/serialization: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("APIError({}) - {}", .0.error_code, .0.error_msg)]
    APIRequest(APIRequestError),
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("Unsuccessful API request")]
    UnsuccessfulAPIRequest,
}

impl From<HTError> for APIError {
    fn from(err: HTError) -> Self {
        Self::HTTP(HTTPError::InvalidType(err))
    }
}

impl From<&str> for APIError {
    fn from(err: &str) -> Self {
        Self::Internal(err.into())
    }
}

pub type APIResult<T, E = APIError> = Result<T, E>;
