use ponyvk_api::errors::APIError;
use ponyvk_http::prelude::HttpError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UpdatesError {
    #[error("Update hasn't field `{0}`")]
    UnknownField(String),
    #[error("Unknown code of fail")]
    UnknownCode,
    #[error("{0}")]
    Http(#[from] HttpError),
    #[error("{0}")]
    API(#[from] APIError),
}

impl From<ponyvk_http::prelude::http_types::Error> for UpdatesError {
    fn from(err: ponyvk_http::prelude::http_types::Error) -> Self {
        Self::Http(HttpError::HttpTypes(err))
    }
}

pub type UpdatesResult<T, E = UpdatesError> = Result<T, E>;
