use crate::errors::DispatchError;
use std::future::Future;
use std::sync::Arc;

pub trait ErrorHandler: Send + Sync + 'static {
    async fn handle(self: Arc<Self>, error: DispatchError);
}

impl<F, Fut> ErrorHandler for F
where
    F: Fn(DispatchError) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send,
{
    async fn handle(self: Arc<Self>, error: DispatchError) {
        self(error).await
    }
}

pub trait OnError {
    async fn on_error<'a, EHandler>(self, error_handler: Arc<EHandler>)
    where
        Self: 'a,
        EHandler: ErrorHandler + Send + Sync,
        Arc<EHandler>: 'a;

    async fn log_on_error(self)
    where
        Self: Sized,
    {
        self.on_error(Arc::new(LoggingErrorHandler::new())).await
    }
}

#[derive(Clone, Copy)]
pub struct IgnoringErrorHandlerSafe;

impl IgnoringErrorHandlerSafe {
    pub fn new() -> Self {
        Self
    }
}

#[allow(unreachable_code)]
impl ErrorHandler for IgnoringErrorHandlerSafe {
    async fn handle(self: Arc<Self>, _: DispatchError) {}
}

pub struct LoggingErrorHandler {
    text: String,
}

impl LoggingErrorHandler {
    pub fn with_custom_text(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    pub fn new() -> Self {
        Self::with_custom_text("Error")
    }
}

impl ErrorHandler for LoggingErrorHandler {
    async fn handle(self: Arc<Self>, error: DispatchError) {
        eprintln!("{text}: {:?}", error, text = self.text);
    }
}
