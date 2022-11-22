use crate::types::responses::APIResponseError;
use ponyvk_http::prelude::{http_types::Error as HTError, HttpError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum APIError {
    #[error("{0}")]
    HTTP(#[from] HttpError),
    #[error("Error during operation with serde_json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("APIError({}) - {}", .0.error_code, .0.error_msg)]
    APIRequest(APIResponseError),
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("Unsuccessful API request")]
    UnsuccessfulAPIRequest,
}

impl From<HTError> for APIError {
    fn from(err: HTError) -> Self {
        Self::HTTP(HttpError::HttpTypes(err))
    }
}

impl From<&str> for APIError {
    fn from(err: &str) -> Self {
        Self::Internal(err.into())
    }
}

pub type APIResult<T, E = APIError> = Result<T, E>;
pub type HandlerResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync + 'static>>;
