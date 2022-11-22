use ponyvk_api::client::context::APIContext;
use ponyvk_api::client::error_dispatcher::ErrorHandlerResult;
use ponyvk_api::client::API;
use ponyvk_api::errors::APIError;
use ponyvk_api::types::responses::APIResponseError;

#[test]
fn test_errors() {
    let mut api = API::from(env!("BOT_TOKEN"));
    api.default_options_mut()
        .error_dispatcher_mut()
        .insert_error_handler(5, |_: APIContext, err: APIResponseError| async move {
            assert_eq!(err.error_code, 5);
            Ok(ErrorHandlerResult::None)
        });

    let api_ctx = api.create_context();
    let rt = tokio::runtime::Runtime::new().unwrap();

    rt.block_on(async {
        let response = api_ctx
            .api_request::<serde_json::Value>(
                "users.get",
                serde_json::json!({
                    "user_ids": -1
                }),
            )
            .await;

        println!("{:?}", response);

        if let Err(APIError::APIRequest(err)) = response {
            assert_eq!(err.error_code, 5);
        }
    })
}
