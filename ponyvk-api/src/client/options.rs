use crate::errors::APIResult;
use crate::tokens::into::IntoToken;
use crate::tokens::token::BaseGetToken;
use crate::types::params::RequestParams;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;
use ponyvk_http::http::SenderHttpClient;
// use crate::client::error_dispatcher::ErrorDispatcher;
use crate::client::sender::{DefaultSenderRequest, SenderHttpRequest};

pub struct APIOptions<Sender: SenderHttpRequest, GetToken: BaseGetToken> {
    sender: Arc<Sender>,
    token: Arc<GetToken>,
    version: Arc<str>,
    language: Arc<str>,
    // error_dispatcher: ErrorDispatcher,
}

impl<Sender: SenderHttpRequest, GetToken: BaseGetToken> Clone for APIOptions<Sender, GetToken> {
    fn clone(&self) -> Self {
        Self {
            sender: Arc::clone(&self.sender),
            token: Arc::clone(&self.token),
            version: Arc::clone(&self.version),
            language: Arc::clone(&self.language)
        }
    }
}

impl<Sender: SenderHttpRequest + Clone, GetToken: BaseGetToken + Clone> Debug for APIOptions<Sender, GetToken> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("APIOptions")
            .field("version", &self.version)
            .field("language", &self.language)
            .finish()
    }
}

impl<Sender: SenderHttpRequest, GetToken: BaseGetToken> APIOptions<Sender, GetToken> {
    pub fn new(token: GetToken, sender: Sender) -> Self {
        Self {
            sender: Arc::new(sender),
            token: Arc::new(token),
            // error_dispatcher: ErrorDispatcher::new(),
            version: Arc::from(crate::API_VERSION),
            language: Arc::from(crate::API_LANG),
        }
    }

    #[inline]
    pub fn sender(&self) -> &Sender {
        &self.sender
    }

    #[inline]
    pub fn token(&self) -> &GetToken {
        &self.token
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
    #[inline]
    pub(crate) fn create_request_params(
        &self,
        params: impl serde::Serialize,
        token: String,
    ) -> APIResult<RequestParams> {
        Ok(RequestParams {
            access_token: token,
            version: Arc::clone(&self.version),
            language: Arc::clone(&self.language),
            others: serde_json::to_value(params)?,
        })
    }
}
