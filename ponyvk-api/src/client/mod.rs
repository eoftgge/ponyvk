pub mod context;
pub mod error_dispatcher;
pub mod options;

pub mod prelude {
    pub use crate::client::context::APIContext;
}

use crate::client::context::APIContext;
use crate::client::options::APIOptions;
use ponyvk_http::extensions::reqwest::ReqwestHttpClient;
use ponyvk_http::http::SenderRequest;

use crate::tokens::into::IntoToken;

pub struct API {
    default_options: APIOptions,
}

impl<T: IntoToken> From<T> for API {
    fn from(token: T) -> Self {
        Self::new(token.into_token(), ReqwestHttpClient::new())
    }
}

impl API {
    pub fn new(token: impl IntoToken, sender: impl SenderRequest) -> Self {
        Self {
            default_options: APIOptions::new(token.into_token(), sender),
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
    pub fn create_context(&self) -> APIContext {
        APIContext::new(self.default_options.clone())
    }
}
