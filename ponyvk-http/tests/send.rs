use ponyvk_http::prelude::TraitHTTPClient;

#[tokio::test]
async fn test_send() {
    let client = ponyvk_http::extensions::reqwest::ReqwestHTTPClient::new();
    let request = http_types::Request::get("https://example.org");
    let response = client.send(request).await.unwrap();
    assert_eq!(response.status(), http_types::StatusCode::Ok);
}
