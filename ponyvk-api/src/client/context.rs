use crate::errors::{APIError, APIResult};
use crate::types::{
    ArcSenderRequest, ErrorHandlerCallable, MethodName, MethodParams, MethodResponse,
    SignalCallbackCallable,
};
use std::any::{Any, TypeId};
use std::collections::HashMap;

pub enum RequestState {
    NotSent,
    Sent,
}

pub enum ResultState {
    Nothing,
    Success,
    HandledError,
    UnhandledError,
}

#[derive(Hash, Eq, PartialEq)]
pub enum Signal {
    OnError,
    BeforeRequest,
    AfterRequest,
}

#[derive(Default)]
pub struct ResultContext {
    pub state: ResultState,
    pub error: Option<APIError>,
    pub error_data: Option<MethodResponse>,
    pub data: Option<MethodResponse>,
}

pub struct RequestContext {
    pub state: RequestState,
    pub result: ResultContext,
    pub method_name: Option<MethodName>,
    pub request_params: Option<MethodParams>,
    request_sender: ArcSenderRequest,
    signals: HashMap<Signal, Vec<SignalCallbackCallable>>,
    error_handlers: HashMap<TypeId, ErrorHandlerCallable>,
}

impl Default for ResultState {
    fn default() -> Self {
        Self::Nothing
    }
}

impl ResultContext {
    pub fn new() -> Self {
        Self {
            state: ResultState::Nothing,
            error: None,
            error_data: None,
            data: None,
        }
    }
}

impl RequestContext {
    pub fn new(
        method_name: MethodName,
        request_params: MethodParams,
        request_sender: ArcSenderRequest,
        noop_error_handlers: Vec<TypeId>,
    ) -> Self {
        let mut error_handlers: HashMap<TypeId, ErrorHandlerCallable> = HashMap::new();
        let mut signals = HashMap::new();
        signals.insert(Signal::OnError, Vec::new());
        signals.insert(Signal::BeforeRequest, Vec::new());
        signals.insert(Signal::AfterRequest, Vec::new());

        noop_error_handlers.into_iter().for_each(|error_id| {
            error_handlers.insert(error_id, |_| Box::pin(async { Ok(()) }));
        });

        Self {
            signals,
            request_sender,
            error_handlers,
            method_name: Some(method_name),
            request_params: Some(request_params),
            state: RequestState::NotSent,
            result: ResultContext::new(),
        }
    }

    pub fn add_handler_error(&mut self, error_id: TypeId, handler: ErrorHandlerCallable) {
        self.error_handlers.insert(error_id, handler);
    }

    pub fn add_signal(&mut self, signal: Signal, callback: SignalCallbackCallable) {
        self.signals
            .get_mut(&signal)
            .expect("Uhm.. It shouldn't be.")
            .push(callback);
    }

    pub async fn send_request(&mut self) -> APIResult<()> {
        self.push_signal(Signal::BeforeRequest).await?;

        let method_name = self
            .method_name
            .take()
            .ok_or_else(|| APIError::from("Fields `method_name` is invalid"))?;
        let request_params = self
            .request_params
            .take()
            .ok_or_else(|| APIError::from("Fields `request_params` is invalid"))?;

        let result = self.request_sender.send(method_name, request_params).await;

        if let Ok(data) = result {
            self.result.state = ResultState::Success;
            self.result.data = Some(data);
        } else if let Err(error_data) = result {
            let error_id = error_data.type_id();
            self.result.error = Some(error_data);

            if self.handle_errors(error_id).await? {
                self.result.state = ResultState::HandledError
            } else {
                self.result.state = ResultState::UnhandledError;
            }

            self.push_signal(Signal::OnError).await?;
        }

        self.state = RequestState::Sent;
        self.push_signal(Signal::AfterRequest).await?;
        Ok(())
    }

    async fn handle_errors(&self, error_id: TypeId) -> APIResult<bool> {
        if let Some(handler) = self.error_handlers.get(&error_id) {
            (*handler)(self).await?;
            return Ok(true);
        }
        Ok(false)
    }

    async fn push_signal(&self, signal: Signal) -> APIResult<()> {
        for callback in self.signals.get(&signal).expect("Uhm.. It shouldn't be.") {
            (*callback)(self).await?;
        }

        Ok(())
    }
}
