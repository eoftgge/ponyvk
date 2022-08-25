use ponyvk_api::api::API;
use ponyvk_api::error_dispatcher::ErrorHandlerResult;
use ponyvk_api::errors::APIError;
use ponyvk_api::prelude::SingleGetToken;

#[test]
fn error_handle() {
    let token = SingleGetToken {
        access_token: "123123".into(),
    };
    let mut api = API::new_with_token(token);
    api.default_options_mut().error_dispatcher_mut().insert_error_handler(
        5,
        |p| async move {
            assert_eq!(p.error.error_code, 5);
            Ok(ErrorHandlerResult::None)
        }
    );

    let api_ctx = api.create_context();
    let rt = tokio::runtime::Runtime::new().unwrap();

    rt.block_on(async {
        let response = api_ctx
            .api_request_raw(
                "users.get",
                serde_json::json!({}),
            )
            .await
            .err()
            .unwrap();

        if let APIError::APIRequest(err) = response {
            assert_eq!(err.error_code, 5);
        }
    })
}