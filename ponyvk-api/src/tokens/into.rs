use crate::tokens::token::{BaseGetToken, SingleGetToken};
use std::sync::Arc;

pub trait IntoToken {
    fn into_token(self) -> Arc<dyn BaseGetToken>;
}

impl<T: BaseGetToken> IntoToken for T {
    fn into_token(self) -> Arc<dyn BaseGetToken> {
        Arc::new(self)
    }
}

impl IntoToken for &str {
    fn into_token(self) -> Arc<dyn BaseGetToken> {
        Arc::new(SingleGetToken {
            access_token: self.into(),
        })
    }
}

impl IntoToken for String {
    fn into_token(self) -> Arc<dyn BaseGetToken> {
        Arc::new(SingleGetToken { access_token: self })
    }
}
