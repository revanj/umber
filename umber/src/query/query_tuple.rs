use crate::{Ecs, entity::Entity, query::query_item::{QueryItem, ReadOnlyQueryItem}, storage::EcsStorage};

pub trait ReadOnlyQueryTuple: QueryTuple {}

pub trait QueryTuple {
    type StoragePtrs: Copy;
    type Item<'q>;
    fn fetch(ecs: &Ecs) -> Self::StoragePtrs;
    unsafe fn shortest(ptrs: &Self::StoragePtrs) -> Option<*mut dyn EcsStorage>;
    unsafe fn fetch_entity<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item<'q>>;
}

impl<A: QueryItem + ReadOnlyQueryItem> ReadOnlyQueryTuple for (A,) {}
impl<A: QueryItem> QueryTuple for (A,) {
    type StoragePtrs = (Option<A::StoragePtr>,);
    type Item<'q> = (A::Item<'q>,);

    fn fetch(ecs: &Ecs) -> Self::StoragePtrs {
        (A::fetch_storage(ecs),)
    }

    unsafe fn shortest(ptrs: &Self::StoragePtrs) -> Option<*mut dyn EcsStorage> {
        A::storage_ptr_to_dyn_storage(ptrs.0)
    }

    unsafe fn fetch_entity<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item<'q>> {
        unsafe { A::storage_entity_to_item(ptrs.0, entity) }.map(|item| (item,))
    }
}

