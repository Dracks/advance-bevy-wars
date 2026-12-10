use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub(crate) mod loader;
pub(crate) mod matrix;
pub type MapPos = (usize, usize);

use crate::{Income, PlayerId, Unit, map::matrix::Matrix};

#[derive(Default, Debug, PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Terrain {
    #[default]
    // None,
    Plain,
    Road,
    Mountain,
    Sea,
    Beach,
    Forest,
    //River,
    //Wall,
    //BreakableWall(bool)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Building {
    pub owner: PlayerId,
    pub income: Income,
    pub build_type: BuildingType,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuildingType {
    City,
    //Town,
    Factory,
    Headquarters,
    //Port,
    Airport,
    //OilRig,
    ComTower,
}

#[derive(Debug, Clone)]
pub struct MapDefinition {
    terrain: Matrix<Terrain>,
    units: HashMap<MapPos, Unit>,
    buildings: HashMap<MapPos, Building>,
}

impl MapDefinition {
    pub fn empty() -> Self {
        Self {
            terrain: Matrix::new(1, 1, Terrain::default()),
            units: Default::default(),
            buildings: Default::default(),
        }
    }
    pub fn width(&self) -> usize {
        self.terrain.cols()
    }

    pub fn height(&self) -> usize {
        self.terrain.rows()
    }

    pub fn get_size(&self) -> (usize, usize) {
        self.terrain.size()
    }

    pub fn get(&self, idx: &MapPos) -> Option<&Terrain> {
        self.terrain.get(idx.0, idx.1)
    }

    pub fn positions(&self) -> Vec<MapPos> {
        self.terrain.keys()
    }

    pub fn terrain(&self) -> &Matrix<Terrain> {
        &self.terrain
    }

    pub fn units(&self) -> &HashMap<MapPos, Unit> {
        &self.units
    }
    pub fn buildings(&self) -> &HashMap<MapPos, Building> {
        &self.buildings
    }
}
