use ponyvk_http::extensions::reqwest::ReqwestHTTPClient;

use crate::client::base::BaseAPIClient;
use crate::client::default::DefaultAPIClient;
use crate::context::APIRequestContext;
use crate::options::APIOptions;
use crate::tokens::into::IntoToken;
use crate::tokens::token::BaseGetToken;
use crate::types::ArcAPIRequestContext;

pub struct API {
    default_options: APIOptions,
}

impl API {
    pub fn new_with_token(tokens: impl IntoToken) -> Self {
        Self {
            default_options: APIOptions::new(
                tokens,
                DefaultAPIClient::new(ReqwestHTTPClient::new()),
            ),
        }
    }

    pub fn new(tokens: impl BaseGetToken, client: impl BaseAPIClient + 'static) -> Self {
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
    pub fn create_context(&self) -> ArcAPIRequestContext {
        APIRequestContext::new(self.default_options.clone())
    }
}
