use crate::client::traits::TraitAPIClient;
use crate::context::error_dispatcher::ErrorDispatcher;
use crate::errors::APIResult;
use crate::tokens::into::IntoToken;
use crate::tokens::strategy::{GetTokenStrategy, RandomGetTokenStrategy};
use crate::tokens::token::BaseGetToken;
use crate::types::params::RequestParams;
use crate::types::AccessToken;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

#[derive(Clone)]
pub struct APIOptions {
    client: Arc<dyn TraitAPIClient>,
    tokens: Vec<Arc<dyn BaseGetToken>>,
    strategy: Arc<dyn GetTokenStrategy>,
    error_dispatcher: ErrorDispatcher,
    version: String,
    language: String,
}

impl Debug for APIOptions {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "APIOptions {{ \n\tversion: {}, \n\tlanguage: {} \n}}",
            self.version, self.language
        )
    }
}

impl APIOptions {
    pub fn new(token: impl IntoToken, client: impl TraitAPIClient) -> Self {
        Self {
            client: Arc::new(client),
            strategy: Arc::new(RandomGetTokenStrategy),
            error_dispatcher: ErrorDispatcher::new(),
            tokens: vec![token.into_token()],
            version: crate::API_VERSION.into(),
            language: crate::API_LANG.into(),
        }
    }

    #[inline]
    pub fn version(&self) -> &str {
        &*self.version
    }

    #[inline]
    pub fn language(&self) -> &str {
        &*self.language
    }

    #[inline]
    pub fn version_mut(&mut self) -> &mut String {
        &mut self.version
    }

    #[inline]
    pub fn language_mut(&mut self) -> &mut String {
        &mut self.language
    }

    #[inline]
    pub fn strategy_mut(&mut self) -> &mut Arc<dyn GetTokenStrategy> {
        &mut self.strategy
    }

    #[inline]
    pub fn add_client(&mut self, client: impl TraitAPIClient) {
        self.client = Arc::new(client);
    }

    #[inline]
    pub fn add_token(&mut self, token: impl IntoToken) {
        self.tokens.push(token.into_token());
    }

    #[inline]
    pub fn get_client(&self) -> &dyn TraitAPIClient {
        &*self.client
    }

    #[inline]
    pub async fn get_token(&self) -> AccessToken {
        self.strategy.get_token(&*self.tokens).await
    }

    #[inline]
    pub fn error_dispatcher(&self) -> &ErrorDispatcher {
        &self.error_dispatcher
    }

    #[inline]
    pub fn error_dispatcher_mut(&mut self) -> &mut ErrorDispatcher {
        &mut self.error_dispatcher
    }

    #[inline]
    pub(crate) fn create_request_params(
        &self,
        params: impl serde::Serialize,
        token: AccessToken,
    ) -> APIResult<RequestParams> {
        Ok(RequestParams {
            access_token: token,
            version: self.version.clone(),
            language: self.language.clone(),
            others: serde_json::to_value(params)?,
        })
    }
}
