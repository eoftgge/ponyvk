use crate::types::AccessToken;
use async_trait::async_trait;

#[async_trait]
pub trait BaseGetToken: Send + Sync + 'static {
    async fn token(&self) -> AccessToken;
}

#[derive(Clone)]
pub struct SingleGetToken {
    pub access_token: String,
}

#[async_trait]
impl BaseGetToken for SingleGetToken {
    async fn token(&self) -> AccessToken {
        self.access_token.clone()
    }
}
