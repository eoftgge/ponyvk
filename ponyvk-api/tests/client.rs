use ponyvk_api::context::context::ResultContext;
use ponyvk_api::context::default::DefaultAPIClient;
use ponyvk_api::context::factory::TraitAPIClient;
use ponyvk_api::types::MethodParams;
use ponyvk_http::extensions::reqwest::ReqwestHttpClient;

#[tokio::test]
async fn test_client() {
    let token = env!("BOT_TOKEN");
    let http = ReqwestHttpClient::new();
    let client = DefaultAPIClient::new(http);
    let params = MethodParams {
        access_token: token.into(),
        version: ponyvk_api::API_VERSION.into(),
        language: "en".into(),
        others: serde_json::json!({
            "user_ids": 1,
        }),
    };
    let mut request = client.create_request("users.get".into(), params);

    request.send_request().await.unwrap();

    if let ResultContext::Success(response) = request.result {
        let response = response["response"][0].as_object().unwrap();
        assert_eq!(response["first_name"], "Pavel");
        assert_eq!(response["last_name"], "Durov");
        assert_eq!(response["id"], 1);
    } else {
        assert!(false);
    }
}
