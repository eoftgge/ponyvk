use ponyvk_api::errors::APIError;
use ponyvk_updates::errors::UpdatesError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DispatchError {
    #[error("{0}")]
    API(#[from] APIError),
    #[error("{0}")]
    Updates(#[from] UpdatesError),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub type DispatchResult<T, E = DispatchError> = Result<T, E>;
