use ponyvk_api::errors::APIError;
use ponyvk_updates::errors::UpdatesError;
use std::fmt::Debug;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DispatchError {
    #[error("{0}")]
    API(#[from] APIError),
    #[error("{0}")]
    Updates(#[from] UpdatesError),
}

pub type DispatchResult<T, E = DispatchError> = Result<T, E>;
pub type HandlerResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync + 'static>>;
