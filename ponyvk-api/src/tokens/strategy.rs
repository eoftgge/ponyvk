use crate::tokens::token::BaseGetToken;
use crate::types::{AccessToken, BotType};
use crate::utils::std_rng;
use async_trait::async_trait;
use dyn_clone::{clone_trait_object, DynClone};
use rand::seq::SliceRandom;

#[async_trait]
pub trait GetTokenStrategy: DynClone + Send + Sync + 'static {
    fn is_bot_type(&self, bot_type: BotType) -> bool; // TODO: maybe unnecessary

    async fn get_token(&self, tokens: &[Box<dyn BaseGetToken>]) -> AccessToken;
}

clone_trait_object!(GetTokenStrategy);

#[derive(Clone)]
pub struct RandomGetTokenStrategy;

#[async_trait]
impl GetTokenStrategy for RandomGetTokenStrategy {
    fn is_bot_type(&self, _: BotType) -> bool {
        true
    }

    async fn get_token(&self, tokens: &[Box<dyn BaseGetToken>]) -> AccessToken {
        tokens.choose(&mut std_rng()).expect("uhmm").token().await
    }
}
