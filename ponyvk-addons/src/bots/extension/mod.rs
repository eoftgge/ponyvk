#[cfg(feature = "runtime-async-std")]
pub mod async_std;
#[cfg(feature = "runtime-tokio")]
pub mod tokio;

pub mod prelude {
    #[cfg(feature = "runtime-async-std")]
    pub use super::async_std::BotLongPollExtension;
    #[cfg(feature = "runtime-tokio")]
    pub use super::tokio::BotLongPollExtension;
}
