use ponyvk_api::api::API;
use ponyvk_api::tokens::token::BotSingleGetToken;

#[test]
fn call_method() {
    let token = BotSingleGetToken {
        access_token: env!("BOT_TOKEN").into(),
    };
    let mut api = API::new_with_token(token);
    *api.default_options_mut().language_mut() = "en".into();

    let api_ctx = api.create_context();
    let rt = tokio::runtime::Runtime::new().unwrap();

    rt.block_on(async {
        let response = api_ctx
            .api_request_raw(
                "users.get",
                serde_json::json!({
                    "user_ids": 1
                }),
            )
            .await
            .unwrap();
        let response = response[0].as_object().unwrap();
        assert_eq!(response["first_name"], "Pavel");
        assert_eq!(response["last_name"], "Durov");
        assert_eq!(response["id"], 1);
    })
}
