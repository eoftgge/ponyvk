use ponyvk_core::context::implement::Context;

pub trait IsCow {
    fn is_cow(&self) -> bool;
}

impl IsCow for Context {
    fn is_cow(&self) -> bool {
        true
    }
}