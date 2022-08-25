use ponyvk_http::prelude::HTTPError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UpdatesError {
    #[error("Unknown code of fail")]
    UnknownCode,
    #[error("Error in HTTP: {0}")]
    HTTP(#[from] HTTPError),
}

pub type UpdatesResult<T, E = UpdatesError> = Result<T, E>;
