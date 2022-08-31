use thiserror::Error;

#[derive(Error, Debug)]
pub enum HTTPError {
    #[error("Invalid method (available: POST/GET/DELETE/PUT)")]
    InvalidMethod,
    #[error("Error during parse url (for example: https://api.vk.com/method/)")]
    ParseUrl,
    #[error("Error during parse content type")]
    ParseContentType,
    #[error("Error during parse status code")]
    ParseStatusCode,
    #[error("{0}")]
    HTTP(http_types::Error),
}

impl From<http_types::Error> for HTTPError {
    fn from(err: http_types::Error) -> Self {
        Self::HTTP(err)
    }
}

pub type HTTPResult<T, E = HTTPError> = Result<T, E>;
