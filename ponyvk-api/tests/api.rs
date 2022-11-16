use ponyvk_api::api::API;

#[tokio::test]
async fn test_api() {
    let mut api = API::from(env!("BOT_TOKEN"));
    *api.default_options_mut().language_mut() = "en".into();

    let api_ctx = api.create_context();
    let response = api_ctx
        .api_request::<serde_json::Value>(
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
}
