use std::error::Error;

pub(crate) type Event = serde_json::Value;

pub trait AsEventStream {
    type Stream: futures::Stream<Item = Result<Event, Self::StreamErr>> + Send;
    type StreamErr: Error;

    fn as_stream(&mut self) -> Self::Stream;
}
