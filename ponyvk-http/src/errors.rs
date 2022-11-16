use thiserror::Error;

#[derive(Error, Debug)]
pub enum HttpError {
    #[error("Invalid method (available: POST/GET/DELETE/PUT)")]
    InvalidMethod,
    #[error("Error during parse url (for example: https://api.vk.com/method/)")]
    ParseUrl,
    #[error("Error during parse content type")]
    ParseContentType,
    #[error("Error during parse status code")]
    ParseStatusCode,
    #[error("{0}")]
    HttpTypes(http_types::Error),
}

impl From<http_types::Error> for HttpError {
    fn from(err: http_types::Error) -> Self {
        Self::HttpTypes(err)
    }
}

pub type HttpResult<T, E = HttpError> = Result<T, E>;
