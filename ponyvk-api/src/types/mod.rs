pub mod params;
pub mod responses;

use crate::client::sender::SenderHttpRequest;
use crate::errors::APIResult;
use crate::types::params::RequestParams;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
// use crate::client::error_dispatcher::{ErrorHandlerParams, ErrorHandlerResult};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub type ArcSenderRequest = Arc<dyn SenderHttpRequest>;
// pub(crate) type FnErrorHandler = Arc<
//     dyn Fn(ErrorHandlerParams) -> BoxFuture<'static, APIResult<ErrorHandlerResult>> + Send + Sync,
// >; // don't clone pointer function therefore Arc

pub enum BotType {
    Bot,
    User,
}
