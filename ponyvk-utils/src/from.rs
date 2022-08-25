use async_trait::async_trait;

#[async_trait]
pub trait AsyncTryFrom<T>: Sized {
    type Error;

    async fn try_from_async(value: T) -> Result<Self, Self::Error>;
}
