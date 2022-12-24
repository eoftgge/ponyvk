use ponyvk_dispatch::dispatching::dispatcher::ProcessEvent;
use ponyvk_http::http::SenderHttpClient;
use ponyvk_updates::longpoll::responses::LongPollUpdate;
use ponyvk_updates::prelude::BotLongPoll;
use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, Sender};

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

    pub async fn run<H: SenderHttpClient>(mut self, mut lp: BotLongPoll<H>) {
        tokio::spawn(async move {
            while let Ok(updates) = lp.get_updates().await {
                for update in updates {
                    let _ = self.sender.send(update).await;
                }
            }
        });

        while let Some(update) = self.receiver.recv().await {
            if let Err(err) = self.dispatcher.process_event(update).await {
                eprintln!("{}", err);
            }
        }
    }
}
