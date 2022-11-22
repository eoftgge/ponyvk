use serde::de::DeserializeOwned;
use std::time::Duration;

pub trait Payload {
    type Output: DeserializeOwned;

    const NAME: &'static str;

    fn timeout_hint(&self) -> Option<Duration> {
        None
    }
}
