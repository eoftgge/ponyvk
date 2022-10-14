use std::sync::Arc;
use crate::tokens::token::BaseGetToken;
use crate::types::AccessToken;
use crate::utils::std_rng;
use async_trait::async_trait;
use rand::seq::SliceRandom;

#[async_trait]
pub trait GetTokenStrategy: Send + Sync + 'static {
    async fn get_token(&self, tokens: &[Arc<dyn BaseGetToken>]) -> AccessToken;
}

pub struct RandomGetTokenStrategy;

#[async_trait]
impl GetTokenStrategy for RandomGetTokenStrategy {
    async fn get_token(&self, tokens: &[Arc<dyn BaseGetToken>]) -> AccessToken {
        tokens.choose(&mut std_rng()).expect("uhmm").token().await
    }
}
