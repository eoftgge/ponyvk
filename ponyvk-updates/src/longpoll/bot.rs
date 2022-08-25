use crate::errors::{UpdatesError, UpdatesResult};
use crate::longpoll::options::LongPollOptions;
use async_recursion::async_recursion;
use ponyvk_api::types::ArcAPIRequestContext;
use ponyvk_http::extensions::reqwest::ReqwestHTTPClient;
use ponyvk_http::prelude::{BaseHTTPClient, http_types::{Method, Request, Url, Body}, HTTPError};
use std::str::FromStr;

pub struct BotLongPoll {
    api_ctx: ArcAPIRequestContext,
    options: LongPollOptions,
    group_id: i64,
    http_client: Box<dyn BaseHTTPClient>,
}

impl BotLongPoll {
    pub async fn new(api_ctx: ArcAPIRequestContext, group_id: i64) -> Self {
        Self {
            group_id,
            api_ctx,
            options: LongPollOptions::new(),
            http_client: Box::new((*api_ctx.options().client().http_client()).clone()),
        }
    }

    pub fn http_client(&self) -> &dyn BaseHTTPClient {
        &*self.http_client
    }

    pub fn http_client_mut(&mut self) -> &mut dyn BaseHTTPClient {
        &mut *self.http_client
    }

    #[async_recursion]
    pub async fn handle_error(
        &mut self,
        error_code: i64,
        error_event: UpdateEvent,
    ) -> UpdatesResult<Vec<BaseBotEvent>> {
        return match error_code {
            1 => {
                self.options.data_mut().ts = error_event.ts.expect("Object is not a field `ts`");
                Ok(self.get_updates().await?)
            }
            2 | 3 => {
                self.update_data().await?;
                Ok(self.get_updates().await?)
            }
            _ => Err(UpdatesError::UnknownCode),
        };
    }

    pub async fn get_updates(&mut self) -> UpdatesResult<Vec<BaseBotEvent>> {
        if self.options.first_request {
            self.update_data().await?;
            self.options.first_request = false;
        }

        let mut request = Request::new(
            Method::Post,
            Url::from_str(&*self.options.url).map_err(|_| HTTPError::ParseUrl)?,
        );
        request.set_body(Body::from_form(self.options.data())?);
        request.set_content_type("application/x-www-form-urlencoded".parse()?);

        let response = self
            .http_client()
            .send(request)
            .await?
            .body_json::<UpdateEvent>()
            .await?;

        match response.updates {
            Some(updates) => {
                self.options.data_mut().ts = response.ts.expect("Object is not a field `ts`");
                Ok(updates)
            }
            None => Ok(self
                .handle_error(
                    response.failed.expect("Object is not a field `failed`"),
                    response,
                )
                .await?),
        }
    }

    async fn update_data(&mut self) -> UpdatesResult<()> {
        self.api_ctx
            .groups()
            .get_long_poll_server(GroupsGetLongPollServerParams {
                group_id: self.group_id,
            })
            .await?,

        Ok(())
    }
}
