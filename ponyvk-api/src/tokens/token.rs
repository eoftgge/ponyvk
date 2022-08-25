use crate::types::{AccessToken, BotType};
use async_trait::async_trait;
use dyn_clone::{clone_trait_object, DynClone};

#[async_trait]
pub trait BaseGetToken: DynClone + Send + Sync + 'static {
    fn bot_type(&self) -> BotType;

    async fn token(&self) -> AccessToken;
}

clone_trait_object!(BaseGetToken);

#[derive(Clone)]
pub struct BotSingleGetToken {
    pub access_token: String,
}

#[async_trait]
impl BaseGetToken for BotSingleGetToken {
    fn bot_type(&self) -> BotType {
        BotType::Bot
    }

    async fn token(&self) -> AccessToken {
        self.access_token.clone()
    }
}

#[derive(Clone)]
pub struct UserSingleGetToken {
    pub access_token: String,
}

#[async_trait]
impl BaseGetToken for UserSingleGetToken {
    fn bot_type(&self) -> BotType {
        BotType::User
    }

    async fn token(&self) -> AccessToken {
        self.access_token.clone()
    }
}
