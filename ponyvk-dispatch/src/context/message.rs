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
        self.update
            .object
            .get("message")?
            .get("text")?
            .as_str()
    }

    #[inline]
    fn peer_id(&self) -> Option<i64> {
        self.update()
            .object
            .get("message")?
            .get("peer_id")?
            .as_i64()
    }

    #[inline]
    fn from_id(&self) -> Option<i64> {
        self.update()
            .object
            .get("message")?
            .get("from_id")?
            .as_i64()
    }
}

pub trait GetArgs {
    fn args_without_prefix<'a>(&self, prefix: impl Into<&'a str>) -> Option<Vec<&str>>;
    fn args_without_index(&self, index: usize) -> Option<Vec<&str>>;
}

impl GetArgs for Context {
    fn args_without_prefix<'a>(&self, prefix: impl Into<&'a str>) -> Option<Vec<&str>> {
        let text = self.text()?.strip_prefix(prefix.into())?;
        Some(
            text
                .split_whitespace()
                .collect(),
        )
    }

    fn args_without_index(&self, index: usize) -> Option<Vec<&str>> {
        let text = self.text()?;
        let mut args = text.split_whitespace().collect::<Vec<&str>>();
        args.remove(index);
        Some(args)
    }
}
