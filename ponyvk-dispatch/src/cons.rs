pub struct Cons<F, S>(pub(crate) F, pub(crate) S);

pub trait HCons: Sized {
    fn cons<T>(self, other: T) -> Cons<Self, T> {
        Cons(self, other)
    }
}

impl<T: Sized> HCons for T {}
