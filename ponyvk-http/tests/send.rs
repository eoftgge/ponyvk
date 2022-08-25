use ponyvk_http::prelude::BaseHTTPClient;

#[test]
fn send() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let client = ponyvk_http::extensions::reqwest::ReqwestHTTPClient::new();
        let request = http_types::Request::post("https://example.org");
        let response = client.send(request).await.unwrap();
        assert_eq!(response.status(), http_types::StatusCode::Ok);
    });
}
