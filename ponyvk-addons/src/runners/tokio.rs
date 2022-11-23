use ponyvk_dispatch::dispatching::dispatcher::ProcessEvent;
use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, Sender};
use ponyvk_updates::longpoll::responses::LongPollUpdate;

pub struct TokioPolling<D: ProcessEvent + Send + Sync> {
    pub sender: Sender<LongPollUpdate>,
    pub receiver: Receiver<LongPollUpdate>,
    pub dispatcher: Arc<D>,
}

impl<D: ProcessEvent + Send + Sync> TokioPolling<D> {
    pub fn new(dispatcher: Arc<D>, buffer: usize) -> Self {
        let (sender, receiver) = tokio::sync::mpsc::channel(buffer);
        Self {
            sender,
            receiver,
            dispatcher,
        }
    }
}
