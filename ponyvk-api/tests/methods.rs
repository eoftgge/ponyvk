use ponyvk_api::api::API;

#[tokio::test]
fn test_methods() {
    let mut api = API::from(env!("BOT_TOKEN"));
    *api.default_options_mut().language_mut() = "en".into();

    let api_ctx = api.create_context();
}
