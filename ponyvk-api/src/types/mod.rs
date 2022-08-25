pub mod params;
pub mod responses;

use crate::client::context::RequestContext;
use crate::client::sender::SenderRequest;
use crate::context::APIRequestContext;
use crate::error_dispatcher::{ErrorHandlerParams, ErrorHandlerResult};
use crate::errors::APIResult;
use crate::types::params::RequestParams;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub type AccessToken = String;
pub type MethodName = String;
pub type MethodNameStatic = &'static str;
pub type MethodParams = RequestParams;
pub type MethodResponse = serde_json::Value;

type RequestContextCallable = fn(&RequestContext) -> BoxFuture<'static, APIResult<()>>;
pub type ErrorHandlerCallable = RequestContextCallable;
pub type SignalCallbackCallable = RequestContextCallable;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub type ArcSenderRequest = Arc<dyn SenderRequest>;
pub type ArcAPIRequestContext = Arc<APIRequestContext>;
pub(crate) type FnErrorHandler = Arc<
    dyn Fn(ErrorHandlerParams) -> BoxFuture<'static, APIResult<ErrorHandlerResult>> + Send + Sync,
>; // don't clone pointer function, because Arc

pub enum BotType {
    Bot,
    User,
}
