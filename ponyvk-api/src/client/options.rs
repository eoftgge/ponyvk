use crate::errors::APIResult;
use crate::tokens::token::BaseGetToken;
use crate::types::params::RequestParams;
use ponyvk_http::http::SenderHttpClient;
use ponyvk_http::prelude::http_types::{Body, Request};
use serde::Serialize;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;
// use crate::client::error_dispatcher::ErrorDispatcher;

pub struct APIOptions {
    http_client: Arc<dyn SenderHttpClient>,
    getter_token: Arc<dyn BaseGetToken>,
    version: Arc<str>,
    language: Arc<str>,
    // error_dispatcher: ErrorDispatcher,
}

impl Clone for APIOptions {
    fn clone(&self) -> Self {
        Self {
            http_client: Arc::clone(&self.http_client),
            getter_token: Arc::clone(&self.getter_token),
            version: Arc::clone(&self.version),
            language: Arc::clone(&self.language),
        }
    }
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
    pub fn new(getter_token: impl BaseGetToken, sender: impl SenderHttpClient) -> Self {
        Self {
            http_client: Arc::new(sender),
            getter_token: Arc::new(getter_token),
            // error_dispatcher: ErrorDispatcher::new(),
            version: Arc::from(crate::API_VERSION),
            language: Arc::from(crate::API_LANG),
        }
    }

    #[inline]
    pub fn http_client(&self) -> &dyn SenderHttpClient {
        &*self.http_client
    }

    #[inline]
    pub fn getter_token(&self) -> &dyn BaseGetToken {
        &*self.getter_token
    }

    #[inline]
    pub fn version(&self) -> &str {
        &*self.version
    }

    #[inline]
    pub fn language(&self) -> &str {
        &*self.language
    }

    /*    #[inline]
    pub fn error_dispatcher(&self) -> &ErrorDispatcher {
        &self.error_dispatcher
    }*/

    /*    #[inline]
        pub fn error_dispatcher_mut(&mut self) -> &mut ErrorDispatcher {
            &mut self.error_dispatcher
        }
    */

    pub(crate) fn create_request<T: Serialize>(
        &self,
        access_token: String,
        method_name: &'static str,
        method_params: T,
    ) -> APIResult<Request> {
        let url = format!("https://api.vk.com/method/{}", method_name);
        let mut request = Request::post(&*url);
        let form = RequestParams {
            access_token,
            version: Arc::clone(&self.version),
            language: Arc::clone(&self.language),
            flatten: method_params,
        };
        request.set_body(Body::from_form(&form)?);
        Ok(request)
    }
}
