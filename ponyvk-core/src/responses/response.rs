use crate::errors::CoreResult;

type ValueType = dyn std::any::Any + Send + Sync;

pub struct HandlerResponse {
    is_filter: bool,
    is_handler: bool,
    value: Box<ValueType>,
}

impl HandlerResponse {
    #[inline]
    pub fn from(slf: Self) -> CoreResult<Self> {
        Ok(slf)
    }

    #[inline]
    pub fn answer(text: impl Into<String>) -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: true,
            value: Box::new(text.into()),
        })
    }

    #[inline]
    pub fn any<T: 'static + Send + Sync>(value: T) -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: true,
            value: Box::new(value),
        })
    }

    #[inline]
    pub fn ok() -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: true,
            value: Box::new(()),
        })
    }

    #[inline]
    pub fn handler_not_found() -> CoreResult<Self> {
        Ok(Self {
            is_handler: false,
            is_filter: true,
            value: Box::new(()),
        })
    }

    #[inline]
    pub fn filter_not_passed() -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: false,
            value: Box::new(()),
        })
    }

    #[inline]
    pub fn is_filter(&self) -> bool {
        self.is_filter
    }

    #[inline]
    pub fn is_handler(&self) -> bool {
        self.is_handler
    }

    #[inline]
    pub fn value(&self) -> &ValueType {
        &*self.value
    }
}
