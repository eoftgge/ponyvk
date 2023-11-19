use crate::errors::DispatchError;
use std::future::Future;
use std::sync::Arc;

pub trait ErrorHandler: Send + Sync + 'static {
    fn handle(self: Arc<Self>, error: DispatchError) -> impl Future<Output = ()> + Send;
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

pub trait OnError where Self: 'static {
    fn on_error<'a, EHandler>(self, error_handler: Arc<EHandler>) -> impl Future<Output = ()> + Send
    where
        Self: 'a,
        EHandler: ErrorHandler + Send + Sync,
        Arc<EHandler>: 'a;

    fn log_on_error(self) -> impl Future<Output = ()> + Send
    where
        Self: Sized,
    {
        self.on_error(Arc::new(LoggingErrorHandler::new()))
    }
}

#[derive(Clone, Copy, Default)]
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
