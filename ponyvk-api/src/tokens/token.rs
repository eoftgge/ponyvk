use crate::types::{AccessToken, BotType};
use async_trait::async_trait;
use dyn_clone::{clone_trait_object, DynClone};

#[async_trait]
pub trait BaseGetToken: DynClone + Send + Sync + 'static {
    fn bot_type(&self) -> Vec<BotType>;

    async fn token(&self) -> AccessToken;
}

clone_trait_object!(BaseGetToken);

#[derive(Clone)]
pub struct SingleGetToken {
    pub access_token: String,
}

#[async_trait]
impl BaseGetToken for SingleGetToken {
    fn bot_type(&self) -> Vec<BotType> {
        vec![BotType::Bot, BotType::User]
    }

    async fn token(&self) -> AccessToken {
        self.access_token.clone()
    }
}
