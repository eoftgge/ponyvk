use std::future::Future;
use std::pin::Pin;
use crate::errors::UpdatesResult;

pub(crate) type ResultPollNext = UpdatesResult<Vec<serde_json::Value>>;
pub type FuturePollNext = Pin<Box<dyn Future<Output = ResultPollNext> + Send + Sync + 'static>>;


pub trait Stream {
    fn poll_next(&mut self) -> FuturePollNext;
}