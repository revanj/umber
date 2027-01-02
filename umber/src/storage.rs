use crate::entity::Entity;

pub mod sparse_set;
pub mod entity_allocator;

// apparently either make component_ptr take *this and deal with agonizing pain
// in each and every container, or UnsafeCell everything and be happy
// Given that I plan to write at least 10 containers, I will UnsafeCell everything
/// # Safety
/// TODO: Write this
pub unsafe trait EcsStorage {
    fn component_ptr(&self, entity: Entity) -> Option<*mut ()>; 
    fn entities(&self) -> Box<dyn Iterator<Item=Entity> + '_>;
}

