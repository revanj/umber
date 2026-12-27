use std::marker::PhantomData;

use crate::entity::Entity;

pub struct Handle<T> {
    pub(crate) entity: Entity,
    pub(crate) _phantom: PhantomData<T>,
} impl<T> Handle<T> {
    pub fn entity(&self) -> Entity { self.entity }
}

pub struct GlobalHandle<T> {
    pub(crate) _phantom: PhantomData<T>,
}
