use ponyvk_dispatch::dispatching::dispatcher::ProcessEvent;
use ponyvk_http::http::SenderRequest;
use ponyvk_updates::poll::responses::LongPollUpdate;
use ponyvk_updates::prelude::BotPolling;
use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, Sender};

pub struct TokioPolling<S: SenderRequest, D: ProcessEvent> {
    receiver: Receiver<LongPollUpdate>,
    sender: Sender<LongPollUpdate>,
    polling: BotPolling<S>,
    dispatcher: Arc<D>,
}

impl<S: SenderRequest, D: ProcessEvent> TokioPolling<S, D> {
    pub fn new(polling: BotPolling<S>, dispatcher: Arc<D>, buffer: usize) -> Self {
        let (sender, receiver) = tokio::sync::mpsc::channel(buffer);

        Self {
            sender,
            receiver,
            polling,
            dispatcher,
        }
    }

    pub async fn run_polling(self) {
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async move {
                tokio::spawn(receiver(self.receiver, Arc::clone(&self.dispatcher)));
                sender(self.sender, self.polling).await;
            })
            .await;
    }
}

async fn receiver<T: ProcessEvent>(mut receiver: Receiver<LongPollUpdate>, dp: Arc<T>) {
    while let Some(update) = receiver.recv().await {
        let dp = Arc::clone(&dp);
        tokio::spawn(async move {
            if let Err(err) = dp.process_event(update).await {
                eprintln!("{}", err);
            }
        });
    }
}

async fn sender<S: SenderRequest>(sender: Sender<LongPollUpdate>, mut polling: BotPolling<S>) {
    loop {
        let updates = polling.get_updates().await.expect("Error in get updates..");

        for update in updates {
            let _ = sender.send(update).await;
        }
    }
}
