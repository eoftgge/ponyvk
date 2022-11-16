pub mod params;
pub mod responses;

use crate::context::error_dispatcher::{ErrorHandlerParams, ErrorHandlerResult};
use crate::errors::APIResult;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub(crate) type FnErrorHandler = Arc<
    dyn Fn(ErrorHandlerParams) -> BoxFuture<'static, APIResult<ErrorHandlerResult>> + Send + Sync,
>; // don't clone pointer function therefore Arc

pub enum BotType {
    Bot,
    User,
}
