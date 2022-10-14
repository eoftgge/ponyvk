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

pub enum ResultContext {
    Nothing,
    Success(MethodResponse),
    UnhandledError(APIError),
    HandledError(Option<MethodResponse>),
}

#[derive(Hash, Eq, PartialEq)]
pub enum Signal {
    OnError,
    BeforeRequest,
    AfterRequest,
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

        for error_id in noop_error_handlers.into_iter() {
            error_handlers.insert(error_id, |_| Box::pin(async { Ok(None) }));
        }

        Self {
            signals,
            request_sender,
            error_handlers,
            method_name: Some(method_name),
            request_params: Some(request_params),
            state: RequestState::NotSent,
            result: ResultContext::Nothing,
        }
    }

    pub fn add_handler_error(&mut self, error_id: TypeId, handler: ErrorHandlerCallable) {
        self.error_handlers.insert(error_id, handler);
    }

    pub fn add_signal(&mut self, signal: &Signal, callback: SignalCallbackCallable) {
        self.signals
            .get_mut(signal)
            .expect("Uhm.. It shouldn't be.")
            .push(callback);
    }

    pub async fn send_request(&mut self) -> APIResult<()> {
        self.push_signal(Signal::BeforeRequest).await?;

        let method_name = self
            .method_name
            .take()
            .expect("Excepted field `self.method_name`");
        let request_params = self
            .request_params
            .take()
            .expect("Excepted field `self.request_params`");

        let result = self.request_sender.send(method_name, request_params).await;

        if let Ok(data) = result {
            self.result = ResultContext::Success(data);
        } else if let Err(error_data) = result {
            let error_id = error_data.type_id();

            if !self.handle_errors(error_id).await? {
                self.result = ResultContext::UnhandledError(error_data);
            }

            self.push_signal(Signal::OnError).await?;
        }

        self.state = RequestState::Sent;
        self.push_signal(Signal::AfterRequest).await?;
        Ok(())
    }

    async fn handle_errors(&mut self, error_id: TypeId) -> APIResult<bool> {
        if let Some(handler) = self.error_handlers.get(&error_id) {
            self.result = ResultContext::HandledError((*handler)(self).await?);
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
