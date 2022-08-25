use ponyvk_api::client::base::BaseAPIClient;
use ponyvk_api::client::default::DefaultAPIClient;
use ponyvk_api::types::MethodParams;
use ponyvk_http::extensions::reqwest::ReqwestHTTPClient;

#[test]
fn run_client() {
    let token = env!("BOT_TOKEN");
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let http = ReqwestHTTPClient::new();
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

        let data = request.result.data.unwrap();
        let response = data["response"][0].as_object().unwrap();
        assert_eq!(response["first_name"], "Pavel");
        assert_eq!(response["last_name"], "Durov");
        assert_eq!(response["id"], 1);
    });
}
