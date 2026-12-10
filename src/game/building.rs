use bevy::prelude::*;

// ToDo: once  the capture logic is moved here, make the parameter private
#[derive(Component, Deref)]
pub struct Captured(pub u8);
