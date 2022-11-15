use ponyvk_http::extensions::reqwest::ReqwestHTTPClient;
use ponyvk_http::http::SenderHttpClient;
use crate::client::context::APIRequestContext;
use crate::client::options::APIOptions;
use crate::client::sender::{DefaultSenderRequest, SenderHttpRequest};

use crate::tokens::into::IntoToken;
use crate::tokens::token::BaseGetToken;

pub struct API<Sender: SenderHttpRequest, GetToken: BaseGetToken> {
    default_options: APIOptions<Sender, GetToken>,
}

impl<T: IntoToken> From<T> for API<DefaultSenderRequest<ReqwestHTTPClient>, T::Out> {
    fn from(token: T) -> Self {
        Self::new(token.into_token(), DefaultSenderRequest::new(ReqwestHTTPClient::new()))
    }
}

impl<Sender: SenderHttpRequest, GetToken: BaseGetToken> API<Sender, GetToken> {
    pub fn new(token: GetToken, sender: Sender) -> Self {
        Self {
            default_options: APIOptions::new(token, sender)
        }
    }

    #[inline]
    pub fn default_options(&self) -> &APIOptions<Sender, GetToken> {
        &self.default_options
    }

    #[inline]
    pub fn default_options_mut(&mut self) -> &mut APIOptions<Sender, GetToken> {
        &mut self.default_options
    }

    #[inline]
    pub fn create_context(&self) -> APIRequestContext<Sender, GetToken> {
        APIRequestContext::new(self.default_options.clone())
    }
}
