#![allow(clippy::wrong_self_convention)]

use super::Context;

pub trait ShortCut {
    fn text(&self) -> Option<&str>;
    fn peer_id(&self) -> Option<i64>;
    fn from_id(&self) -> Option<i64>;
}

impl ShortCut for Context {
    #[inline]
    fn text(&self) -> Option<&str> {
        self.event
            .get("object")?
            .get("message")?
            .get("text")?
            .as_str()
    }

    #[inline]
    fn peer_id(&self) -> Option<i64> {
        self.event()["object"]["message"]["peer_id"].as_i64()
    }

    #[inline]
    fn from_id(&self) -> Option<i64> {
        self.event()["object"]["message"]["from_id"].as_i64()
    }
}

pub trait GetArgs {
    fn args(&self, command: impl Into<String>) -> Option<Vec<String>>;
}

impl GetArgs for Context {
    fn args(&self, command: impl Into<String>) -> Option<Vec<String>> {
        let text = self.text()?;
        let text_without_prefix = text.strip_prefix(&command.into())?;
        Some(
            text_without_prefix
                .split_whitespace()
                .map(|x| x.to_string())
                .collect(),
        )
    }
}
