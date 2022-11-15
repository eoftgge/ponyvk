use crate::tokens::token::{BaseGetToken, SingleGetToken};
use std::sync::Arc;

pub trait IntoToken {
    type Out: BaseGetToken;

    fn into_token(self) -> Self::Out;
}

impl<T: BaseGetToken> IntoToken for T {
    type Out = T;

    fn into_token(self) -> Self::Out {
        self
    }
}

impl IntoToken for &str {
    type Out = SingleGetToken;

    fn into_token(self) -> Self::Out {
        SingleGetToken { access_token: self.into(), }
    }
}

impl IntoToken for String {
    type Out = SingleGetToken;
    
    fn into_token(self) -> Self::Out {
        SingleGetToken { access_token: self }
    }
}
