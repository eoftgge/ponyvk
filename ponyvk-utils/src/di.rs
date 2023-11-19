// thx to teloxide

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt::{Formatter, Write};
use std::sync::Arc;

type ValueType = dyn Any + Send + Sync + 'static;

#[derive(Clone)]
pub struct DependencyInner {
    pub(crate) typename: &'static str,
    pub(crate) inner: Arc<ValueType>,
}

impl std::fmt::Debug for DependencyInner {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "DependencyInner({})", self.typename)
    }
}

#[derive(Default, Clone, Debug)]
pub struct DependencyMap {
    map: HashMap<TypeId, DependencyInner>,
}

impl DependencyMap {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert<T: Any + Send + Sync>(&mut self, value: T) {
        self.map.insert(
            TypeId::of::<T>(),
            DependencyInner {
                inner: Arc::new(value),
                typename: std::any::type_name::<T>(),
            },
        );
    }

    pub fn insert_container(&mut self, container: Self) {
        self.map.extend(container.map);
    }

    pub fn remove<T: Any + Send + Sync>(&mut self) {
        self.map.remove(&TypeId::of::<T>());
    }

    /// # Panics
    /// Will panic if type isn't available
    #[must_use]
    pub fn get<T: Any + Send + Sync>(&self) -> Arc<T> {
        self.map
            .get(&TypeId::of::<T>())
            .unwrap_or_else(|| {
                panic!(
                    "{} was requested, but not provided. Available types:\n{}",
                    std::any::type_name::<T>(),
                    self.available_types()
                )
            })
            .inner
            .clone()
            .downcast::<T>()
            .expect("meh...")
    }

    fn available_types(&self) -> String {
        let mut types = String::new();

        for value in self.map.values() {
            writeln!(types, "\t{}", value.typename).unwrap();
        }

        types
    }
}

#[macro_export]
macro_rules! deps {
    ($($dep:expr),*) => {
        {
            // In the case if this macro receives zero arguments.
            #[allow(unused_mut)]
            let mut map = $crate::di::DependencyMap::new();
            $(map.insert($dep);)*
            map
        }
    }
}
