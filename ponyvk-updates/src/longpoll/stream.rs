use ponyvk_api::client::prelude::APIContext;
use ponyvk_http::prelude::http_types::{Body, Request};
use ponyvk_http::prelude::SenderHttpClient;
use crate::errors::{UpdatesError, UpdatesResult};
use crate::longpoll::options::LongPollOptions;
use crate::longpoll::responses::LongPollResponse;
use crate::stream::Stream;

pub struct BotPollingStream<H: SenderHttpClient> {
    http_client: H,
    options: LongPollOptions,
    group_id: u64,
    api_ctx: APIContext,
}

impl<H: SenderHttpClient> BotPollingStream<H> {
    fn make_request(&self) -> Request {
        let mut request = Request::post(self.options.url());
        request.set_body(Body::from_form(self.options.data())?);
        request
    }
}

impl<H: SenderHttpClient> Stream for BotPollingStream<H> {
    fn poll_next(&mut self) -> crate::stream::FuturePollNext {
        let future = async move {
            loop {
                let response = self.http_client
                    .send(self.make_request())
                    .await?
                    .body_json::<LongPollResponse>()
                    .await?;

                match response.updates {
                    Some(updates) => {
                        self.options.data_mut().ts = response.ts;
                        break UpdatesResult::Ok(updates);
                    }
                    None => match response.failed.ok_or(UpdatesError::UnknownCode)? {
                        1 => {
                            self.options.data_mut().ts = response.ts;
                            continue;
                        }
                        2 | 3 => {
                            self.update_data().await?;
                            continue;
                        }
                        _ => break UpdatesResult::Err(UpdatesError::UnknownCode),
                    }
                }
            }
        };
        
        Box::pin(future)
    }
}