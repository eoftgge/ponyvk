use ponyvk_dispatch::dispatching::dispatcher::ProcessEvent;
use ponyvk_updates::Update;
use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, Sender};

pub struct TokioPolling<D: ProcessEvent + Send + Sync> {
    pub sender: Sender<Update>,
    pub receiver: Receiver<Update>,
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
