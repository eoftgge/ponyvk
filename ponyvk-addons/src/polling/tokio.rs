use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, Sender};
use ponyvk_dispatch::dispatching::dispatcher::ProcessEvent;
use ponyvk_http::http::SenderHttpClient;
use ponyvk_updates::longpoll::responses::LongPollUpdate;
use ponyvk_updates::prelude::BotLongPoll;

pub struct TokioPolling<H: SenderHttpClient, D: ProcessEvent> {
    receiver: Receiver<LongPollUpdate>,
    sender: Sender<LongPollUpdate>,
    longpoll: BotLongPoll<H>,
    dispatcher: Arc<D>,
}

impl<H: SenderHttpClient, D: ProcessEvent> TokioPolling<H, D> {
    pub fn new(longpoll: BotLongPoll<H>, dispatcher: Arc<D>, buffer: usize) -> Self {
        let (sender, receiver) = tokio::sync::mpsc::channel(buffer);

        Self {
            sender, receiver, longpoll, dispatcher
        }
    }

    pub async fn run_polling(self) {
        let local = tokio::task::LocalSet::new();
        local.run_until(async move {
            tokio::task::spawn_local(receiver(self.receiver, Arc::clone(&self.dispatcher)));
            sender(self.sender, self.longpoll).await;
        }).await;
    }
}

async fn receiver<T: ProcessEvent>(mut receiver: Receiver<LongPollUpdate>, dp: Arc<T>) {
    while let Some(update) = receiver.recv().await {
        let dp = Arc::clone(&dp);
        tokio::task::spawn_local(async move {
            if let Err(err) = dp.process_event(update).await {
                eprintln!("{}", err);
            }
        });
    }
}

async fn sender<H: SenderHttpClient>(sender: Sender<LongPollUpdate>, mut lp: BotLongPoll<H>) {
    loop {
        let updates = lp.get_updates().await.expect("Error in get updates..");

        for update in updates {
            let _ = sender.send(update).await;
        }
    }
}