use crate::client::base::BaseAPIClient;
use crate::context::error_dispatcher::ErrorDispatcher;
use crate::errors::APIResult;
use crate::tokens::into::IntoToken;
use crate::tokens::strategy::{GetTokenStrategy, RandomGetTokenStrategy};
use crate::tokens::token::BaseGetToken;
use crate::types::params::RequestParams;
use crate::types::AccessToken;
use rand::seq::SliceRandom;
use std::fmt::Formatter;

#[derive(Clone)]
pub struct APIOptions {
    clients: Vec<Box<dyn BaseAPIClient>>,
    tokens: Vec<Box<dyn BaseGetToken>>,
    strategy: Box<dyn GetTokenStrategy>,
    error_dispatcher: ErrorDispatcher,
    version: String,
    language: String,
}

impl std::fmt::Debug for APIOptions {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "APIOptions {{ \n\tversion: {}, \n\tlanguage: {} \n}}",
            self.version, self.language
        )
    }
}

impl APIOptions {
    pub fn new(token: impl IntoToken, client: impl BaseAPIClient) -> Self {
        Self {
            clients: vec![Box::new(client)],
            tokens: vec![token.into_token()],
            strategy: Box::new(RandomGetTokenStrategy),
            error_dispatcher: ErrorDispatcher::new(),
            version: crate::API_VERSION.into(),
            language: crate::API_LANG.into(),
        }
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
    pub fn strategy_mut(&mut self) -> &mut dyn GetTokenStrategy {
        &mut *self.strategy
    }

    #[inline]
    pub fn add_client(&mut self, client: impl BaseAPIClient) {
        self.clients.push(Box::new(client));
    }

    #[inline]
    pub fn add_token(&mut self, token: impl IntoToken) {
        self.tokens.push(token.into_token());
    }

    #[inline]
    pub fn get_client(&self) -> &dyn BaseAPIClient {
        &**self
            .clients
            .choose(&mut rand::thread_rng())
            .expect("Oops, it seem an unexpected error has occurred...")
    }

    #[inline]
    pub async fn get_token(&self) -> AccessToken {
        self.strategy.get_token(&self.tokens).await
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
    pub fn create_request_params(
        &self,
        params: impl serde::Serialize,
        token: AccessToken,
    ) -> APIResult<RequestParams> {
        Ok(RequestParams {
            access_token: token,
            version: self.version.to_owned(),
            language: self.language.to_owned(),
            others: serde_json::to_value(params)?,
        })
    }
}
