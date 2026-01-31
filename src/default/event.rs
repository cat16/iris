use iris_core::Event;

#[derive(Eq, PartialEq, Hash, Clone)]
pub struct Submit;
impl Event for Submit {}

#[derive(Eq, PartialEq, Hash, Clone)]
pub struct Edited;
impl Event for Edited {}
