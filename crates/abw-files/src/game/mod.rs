use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{MapPos, PlayerId, Unit};

pub(crate) mod loader;

#[derive(Debug, Clone)]
pub struct Game {
    pub map: String,
    pub players: Vec<Player>,
    pub units: HashMap<MapPos, Unit>,
    pub buildings: HashMap<MapPos, PlayerId>,
    pub current_player: PlayerId,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Player {
    id: PlayerId,
    money: u32,
}

impl Player {
    pub fn new(id: PlayerId, money: u32) -> Self {
        Self { id, money }
    }

    pub fn id(&self) -> PlayerId {
        self.id
    }

    pub fn money(&self) -> u32 {
        self.money
    }
}
