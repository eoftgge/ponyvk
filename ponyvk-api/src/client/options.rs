use crate::client::error_dispatcher::ErrorDispatcher;
use crate::errors::APIResult;
use crate::tokens::token::BaseGetToken;
use crate::types::params::RequestParams;
use ponyvk_http::http::SenderRequest;
use ponyvk_http::prelude::http_types::{Body, Request};
use serde::Serialize;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

#[derive(Clone)]
pub struct APIOptions {
    sender_request: Arc<dyn SenderRequest>,
    getter_token: Arc<dyn BaseGetToken>,
    version: String,
    language: String,
    error_dispatcher: ErrorDispatcher,
}

impl Debug for APIOptions {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("APIOptions")
            .field("version", &self.version)
            .field("language", &self.language)
            .finish()
    }
}

impl APIOptions {
    pub fn new(getter_token: impl BaseGetToken, sender: impl SenderRequest) -> Self {
        Self {
            sender_request: Arc::new(sender),
            getter_token: Arc::new(getter_token),
            version: crate::API_VERSION.into(),
            language: crate::API_LANG.into(),
            error_dispatcher: ErrorDispatcher::new(),
        }
    }

    #[inline]
    pub fn sender_request(&self) -> &dyn SenderRequest {
        &*self.sender_request
    }

    #[inline]
    pub fn sender_request_mut(&mut self) -> &mut Arc<dyn SenderRequest> {
        &mut self.sender_request
    }

    #[inline]
    pub fn getter_token(&self) -> &dyn BaseGetToken {
        &*self.getter_token
    }

    #[inline]
    pub fn getter_token_mut(&mut self) -> &mut Arc<dyn BaseGetToken> {
        &mut self.getter_token
    }

    #[inline]
    pub fn version(&self) -> &str {
        &self.version
    }

    #[inline]
    pub fn version_mut(&mut self) -> &mut String {
        &mut self.version
    }

    #[inline]
    pub fn language(&self) -> &str {
        &self.language
    }

    #[inline]
    pub fn language_mut(&mut self) -> &mut String {
        &mut self.language
    }

    #[inline]
    pub fn error_dispatcher(&self) -> &ErrorDispatcher {
        &self.error_dispatcher
    }

    #[inline]
    pub fn error_dispatcher_mut(&mut self) -> &mut ErrorDispatcher {
        &mut self.error_dispatcher
    }

    pub(crate) fn create_request<T: Serialize>(
        &self,
        access_token: String,
        method_name: impl Into<String>,
        method_params: T,
    ) -> APIResult<Request> {
        let url = format!("https://api.vk.com/method/{}", method_name.into());
        let mut request = Request::post(&*url);
        let form = RequestParams {
            access_token,
            version: self.version(),
            language: self.language(),
            flatten: method_params,
        };
        request.set_body(Body::from_form(&form)?);
        Ok(request)
    }
}
