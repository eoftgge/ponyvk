#[macro_export]
macro_rules! impl_into_future {
    (
        impl $builder:ident
    ) => {
        impl ::core::future::IntoFuture for $builder {
            type Output = $crate::errors::APIResult<<Self as Payload>::Output>;
            type IntoFuture = $crate::types::BoxFuture<'static, Self::Output>;

            fn into_future(mut self) -> Self::IntoFuture {
                ::std::boxed::Box::pin(async move {
                    let api_ctx = self.api_ctx.take().unwrap();
                    api_ctx.api_request(<Self as Payload>::NAME, self).await
                })
            }
        }
    };
}
