pub mod params;
pub mod responses;

use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub enum BotType {
    Bot,
    User,
}
