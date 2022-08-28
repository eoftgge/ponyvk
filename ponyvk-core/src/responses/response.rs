use crate::errors::CoreResult;
use std::any::{Any, TypeId};

type ValueType = dyn Any + Send + Sync;

pub struct HandlerResponse {
    is_filter: bool,
    is_handler: bool,
    value: Option<Box<ValueType>>,
}

impl HandlerResponse {
    pub const HANDLER_NOT_FOUND: CoreResult<Self> = Ok(Self {
        is_handler: false,
        is_filter: true,
        value: None,
    });
    pub const FILTER_NOT_PASSED: CoreResult<Self> = Ok(Self {
        is_handler: true,
        is_filter: false,
        value: None,
    });

    #[inline]
    pub fn into_result(self) -> CoreResult<Self> {
        Ok(self)
    }

    #[inline]
    pub fn answer(text: impl Into<String>) -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: true,
            value: Some(Box::new(text.into())),
        })
    }

    #[inline]
    pub fn any<T: 'static + Send + Sync>(value: T) -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: true,
            value: Some(Box::new(value)),
        })
    }

    #[inline]
    pub fn ok() -> CoreResult<Self> {
        Ok(Self {
            is_handler: true,
            is_filter: true,
            value: None,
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
        self.value.as_deref().expect("Field `value` is None")
    }

    #[inline]
    pub fn type_id(&self) -> TypeId {
        if let Some(some) = self.value.as_deref() {
            return some.type_id();
        }
        TypeId::of::<*const ()>()
    }

    #[inline]
    pub fn get<T: 'static>(&self) -> &T {
        self.value()
            .downcast_ref::<T>()
            .expect("Don't match types in caster..")
    }
}
