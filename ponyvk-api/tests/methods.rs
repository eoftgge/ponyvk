use ponyvk_api::api::API;

#[tokio::test]
async fn test_methods() {
    let mut api = API::from(env!("BOT_TOKEN"));
    *api.default_options_mut().language_mut() = "en".into();

    let api_ctx = api.create_context();
    // let _ = api_ctx
    //     .messages()
    //     .send()
    //     .random_id(0)
    //     .message("val")
    //     .peer_id(2_000_001);
}
