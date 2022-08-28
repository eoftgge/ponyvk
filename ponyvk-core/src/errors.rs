use ponyvk_api::errors::APIError;
use ponyvk_updates::errors::UpdatesError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("{0}")]
    API(#[from] APIError),
    #[error("{0}")]
    Updates(#[from] UpdatesError),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub type CoreResult<T, E = CoreError> = Result<T, E>;
