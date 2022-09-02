use crate::errors::{UpdatesError, UpdatesResult};
use crate::longpoll::options::LongPollOptions;
use crate::Update;
use async_recursion::async_recursion;
use ponyvk_api::context::APIRequestContext;
use ponyvk_http::prelude::{
    http_types::{Body, Method, Request, Url},
    BaseHTTPClient, HTTPError,
};
use ponyvk_http::ArcHTTPClient;
use ponyvk_types::params::groups::GroupsGetLongPollServerParams;
use ponyvk_types::responses::groups::GroupsGetLongPollServerResponse;
use std::str::FromStr;
use std::sync::Arc;

pub struct BotLongPoll {
    api_ctx: APIRequestContext,
    options: LongPollOptions,
    group_id: u64,
    http_client: Arc<dyn BaseHTTPClient>,
}

impl BotLongPoll {
    pub async fn new(api_ctx: APIRequestContext, group_id: u64) -> UpdatesResult<BotLongPoll> {
        let mut longpoll = Self {
            group_id,
            api_ctx: api_ctx.clone(),
            options: LongPollOptions::new(),
            http_client: api_ctx.options().get_client().http_client(),
        };
        longpoll.update_data().await?;

        Ok(longpoll)
    }

    pub fn http_client(&self) -> &dyn BaseHTTPClient {
        &*self.http_client
    }

    pub fn http_client_mut(&mut self) -> &mut ArcHTTPClient {
        &mut self.http_client
    }

    #[async_recursion]
    pub async fn handle_error(
        &mut self,
        error_code: i64,
        error_event: Update,
    ) -> UpdatesResult<Vec<Update>> {
        return match error_code {
            1 => {
                self.options.data_mut().ts = error_event["ts"]
                    .as_str()
                    .ok_or_else(|| UpdatesError::UnknownField("ts".into()))?
                    .into();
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
        let mut request = Request::new(
            Method::Post,
            Url::from_str(self.options.url()).map_err(|_| HTTPError::ParseUrl)?,
        );
        request.set_body(Body::from_form(self.options.data())?);
        request.set_content_type("application/x-www-form-urlencoded".parse()?);

        let response = self
            .http_client()
            .send(request)
            .await?
            .body_json::<Update>()
            .await?;

        match response.get("updates") {
            Some(updates) => {
                self.options.data_mut().ts = response["ts"]
                    .as_str()
                    .ok_or_else(|| UpdatesError::UnknownField("ts".into()))?
                    .into();
                Ok(updates
                    .as_array()
                    .ok_or_else(|| UpdatesError::UnknownField("updates".into()))?
                    .to_vec())
            }
            None => Ok(self
                .handle_error(
                    response["failed"]
                        .as_i64()
                        .ok_or_else(|| UpdatesError::UnknownField("failed".into()))?,
                    response,
                )
                .await?),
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
