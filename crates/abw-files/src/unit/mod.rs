use std::collections::HashMap;

pub(crate) mod loader;

use serde::{Deserialize, Serialize};

use crate::{Health, PlayerId, Terrain};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UnitDefinition {
    pub name: String,
    #[serde(rename = "type")]
    pub unit_type: UnitType,
    pub price: u32,
    pub actions: Vec<ActionsDef>,
    pub movement: MovementDefinition,
    #[serde(default)]
    pub weapons: Vec<WeaponsDefinition>,
    #[serde(default = "default_capture")]
    pub capture: u8,
}

fn default_capture() -> u8 {
    10
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActionsDef {
    pub phase: u8,
    #[serde(flatten)]
    pub action: ActionType,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum ActionType {
    Movement(ActionMovement),
    // Will be used, without selecting any weapon, this means, it uses the first that has bullets
    // Maybe it should auto-select the best for the enemy.
    Attack,
    Capture,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActionMovement {
    pub points: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MovementDefinition {
    costs: HashMap<Terrain, u32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WeaponsDefinition {
    pub damages: HashMap<String, u32>,
    pub bullets: Option<u8>,
}

impl MovementDefinition {
    pub fn cost(&self, terrain: &Terrain) -> Option<u32> {
        self.costs.get(terrain).copied()
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Unit {
    pub owner: PlayerId,
    pub health: Health,
    pub unit_type: UnitType,
    pub action_done: bool,
}

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum UnitType {
    Infantry,
    Mech,
    Reccon,
    Tank,
}

/* impl UnitType {
    pub fn to_definition(&self) -> UnitDefinition {
        match self {
            Self::Infantry => UnitDefinition::infantry(),
            Self::Reccon => UnitDefinition::reccon(),
            unit_type => todo!("Unimplemented unit type: {:?}", unit_type),
        }
    }
} */
