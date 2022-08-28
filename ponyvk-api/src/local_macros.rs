pub mod methods {
    macro_rules! create_methods {
        (
            struct $category_ident:ident {
                $(
                    $method_ident:ident($method_params:ty) -> $method_response:ty
                ),* $(,)?
            }
        ) => {
            use $crate::errors::APIResult;
            use $crate::context::APIRequestContext;

            pub struct $category_ident {
                api_ctx: APIRequestContext,
            }

            impl $category_ident {
                pub fn new(api_ctx: APIRequestContext) -> Self {
                    Self { api_ctx }
                }

                $(
                    pub async fn $method_ident(&self, params: $method_params) -> APIResult<$method_response> {
                        let name = format!("{}.{}", stringify!($category_ident), stringify!($method_ident));
                        self.api_ctx.api_request(name, params).await
                    }
                )*
            }
        };
    }
    pub(crate) use create_methods;
}
