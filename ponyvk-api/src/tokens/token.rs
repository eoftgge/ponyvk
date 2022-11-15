#[async_trait::async_trait]
pub trait BaseGetToken: Send + Sync + 'static {
    async fn get_token(&self) -> String;
}

#[derive(Clone)]
pub struct SingleGetToken {
    pub access_token: String,
}

#[async_trait::async_trait]
impl BaseGetToken for SingleGetToken {
    async fn get_token(&self) -> String {
        self.access_token.clone()
    }
}
