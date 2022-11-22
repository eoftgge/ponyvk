use crate::errors::{UpdatesError, UpdatesResult};
use crate::longpoll::options::LongPollOptions;
use crate::longpoll::responses::LongPollResponse;
use crate::Update;
use async_recursion::async_recursion;
use ponyvk_api::client::context::APIContext;
use ponyvk_http::http::SenderHttpClient;
use ponyvk_http::prelude::http_types::{Body, Request};
use ponyvk_types::params::groups::GroupsGetLongPollServerParams;
use ponyvk_types::responses::groups::GroupsGetLongPollServerResponse;

pub struct BotLongPoll<H: SenderHttpClient> {
    api_ctx: APIContext,
    options: LongPollOptions,
    group_id: u64,
    http_client: H,
}

impl<H: SenderHttpClient> BotLongPoll<H> {
    pub async fn new(api_ctx: APIContext, group_id: u64, http_client: H) -> UpdatesResult<Self> {
        let mut lp = Self {
            group_id,
            http_client,
            api_ctx,
            options: LongPollOptions::new(),
        };
        lp.update_data().await?;

        Ok(lp)
    }

    #[async_recursion]
    pub async fn handle_error(
        &mut self,
        error_response: LongPollResponse,
    ) -> UpdatesResult<Vec<Update>> {
        return match error_response
            .failed
            .ok_or(UpdatesError::UnknownCode)?
        {
            1 => {
                self.options.data_mut().ts = error_response.ts;
                Ok(self.get_updates().await?)
            }
            2 | 3 => {
                self.update_data().await?;
                Ok(self.get_updates().await?)
            }
            _ => Err(UpdatesError::UnknownCode),
        };
    }

    pub async fn get_updates(&mut self) -> UpdatesResult<Vec<Update>> {
        let mut request = Request::post(self.options.url());
        request.set_body(Body::from_form(self.options.data())?);

        let response = self
            .http_client
            .send(request)
            .await?
            .body_json::<LongPollResponse>()
            .await?;

        match response.updates {
            Some(updates) => {
                self.options.data_mut().ts = response.ts;
                Ok(updates)
            }
            None => Ok(self.handle_error(response).await?),
        }
    }

    async fn update_data(&mut self) -> UpdatesResult<()> {
        let response = self
            .api_ctx
            .api_request::<GroupsGetLongPollServerResponse>(
                "groups.getLongPollServer",
                GroupsGetLongPollServerParams {
                    group_id: self.group_id,
                },
            )
            .await?;

        let data_mut = self.options.data_mut();
        data_mut.key = response.key;
        data_mut.ts = response.ts;
        *self.options.url_mut() = response.server;

        Ok(())
    }
}
