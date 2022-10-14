use ponyvk_http::extensions::reqwest::ReqwestHTTPClient;

use crate::client::default::DefaultAPIClient;
use crate::client::traits::TraitAPIClient;
use crate::context::options::APIOptions;
use crate::context::APIRequestContext;
use crate::tokens::into::IntoToken;

pub struct API {
    default_options: APIOptions,
}

impl<T: IntoToken> From<T> for API {
    fn from(tokens: T) -> Self {
        Self::new(tokens, DefaultAPIClient::new(ReqwestHTTPClient::new()))
    }
}

impl API {
    pub fn new(tokens: impl IntoToken, client: impl TraitAPIClient + 'static) -> Self {
        Self {
            default_options: APIOptions::new(tokens, client),
        }
    }

    #[inline]
    pub fn default_options(&self) -> &APIOptions {
        &self.default_options
    }

    #[inline]
    pub fn default_options_mut(&mut self) -> &mut APIOptions {
        &mut self.default_options
    }

    #[inline]
    pub fn create_context(&self) -> APIRequestContext {
        APIRequestContext::new(self.default_options.clone())
    }
}
