use crate::util::HashMap;
use std::{
    any::TypeId,
    marker::Unsize,
    ops::{Deref, DerefMut},
};

pub struct TypeMap<Trait: ?Sized> {
    map: HashMap<TypeId, Box<Trait>>,
}

impl<Trait: ?Sized> TypeMap<Trait> {
    pub fn set_type<T: Unsize<Trait> + 'static>(&mut self, val: T) {
        self.map
            .insert(TypeId::of::<T>(), Box::new(val) as Box<Trait>);
    }

    pub fn type_mut<T: Unsize<Trait> + 'static>(&mut self) -> Option<&mut T> {
        Some(Self::convert_mut(self.map.get_mut(&TypeId::of::<T>())?))
    }

    pub fn type_or_default<T: Default + Unsize<Trait> + 'static>(&mut self) -> &mut T {
        Self::convert_mut(
            self.map
                .entry(TypeId::of::<T>())
                .or_insert(Box::new(T::default()) as Box<Trait>),
        )
    }

    fn convert_mut<T: Unsize<Trait>>(entry: &mut Box<Trait>) -> &mut T {
        // allegedly this is just what Any does...
        unsafe { &mut *(entry.as_mut() as *mut Trait as *mut T) }
    }
}

impl<T: ?Sized> Deref for TypeMap<T> {
    type Target = HashMap<TypeId, Box<T>>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl<T: ?Sized> DerefMut for TypeMap<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl<T: ?Sized> Default for TypeMap<T> {
    fn default() -> Self {
        Self {
            map: Default::default(),
        }
    }
}
