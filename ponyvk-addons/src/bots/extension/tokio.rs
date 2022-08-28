use ponyvk_core::dispatcher::Dispatcher;
use ponyvk_core::errors::CoreResult;
use ponyvk_updates::longpoll::bot::BotLongPoll;
use ponyvk_updates::Update;
use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, Sender};

pub struct BotLongPollExtension {
    longpoll: BotLongPoll,
    dispatcher: Dispatcher,
}

async fn updates_listener(
    dispatcher: Dispatcher,
    mut receiver: Receiver<Update>,
) -> CoreResult<()> {
    let dp = Arc::new(dispatcher);

    while let Some(update) = receiver.recv().await {
        let moved = Arc::clone(&dp);

        tokio::spawn(async move {
            if let Err(err) = moved.process_event(update).await {
                eprintln!("{}", err);
            }
        });
    }

    Ok(())
}

async fn updates_sender(mut longpoll: BotLongPoll, sender: Sender<Update>) -> CoreResult<()> {
    loop {
        for update in longpoll.get_updates().await? {
            let _ = sender.send(update).await;
        }
    }
}

impl BotLongPollExtension {
    pub fn new(dispatcher: Dispatcher, longpoll: BotLongPoll) -> Self {
        Self {
            longpoll,
            dispatcher,
        }
    }

    pub async fn run_polling(self) {
        let (sender, receiver) = tokio::sync::mpsc::channel(32);
        let result = tokio::join! {
            updates_listener(self.dispatcher, receiver),
            updates_sender(self.longpoll, sender)
        };
        result.0.unwrap();
        result.1.unwrap();
    }
}
