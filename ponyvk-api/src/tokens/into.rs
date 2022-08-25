use crate::tokens::token::{SingleGetToken, BaseGetToken};

pub trait IntoToken {
    fn into_token(self) -> Box<dyn BaseGetToken>;
}

impl<T: BaseGetToken> IntoToken for T {
    fn into_token(self) -> Box<dyn BaseGetToken> {
        Box::new(self)
    }
}

impl IntoToken for &str {
    fn into_token(self) -> Box<dyn BaseGetToken> {
        Box::new(SingleGetToken {
            access_token: self.into()
        })
    }
}

impl IntoToken for String {
    fn into_token(self) -> Box<dyn BaseGetToken> {
        Box::new(SingleGetToken {
            access_token: self
        })
    }
}
