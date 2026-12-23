use std::fmt::Display;
use std::fmt::Debug;

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Entity {
    index: u32,
    generation: u32,
}
impl Entity {
    pub(crate) fn new(index: u32, generation: u32) -> Self {
        Self {
            index,
            generation
        }
    }

    pub fn index(&self) -> u32 { self.index }
    pub fn generation(&self) -> u32 { self.generation }
}

impl Display for Entity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
	    write!(f, "(Generation {}, ID {})", self.generation(), self.index())
    }
}
impl Debug for Entity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}
