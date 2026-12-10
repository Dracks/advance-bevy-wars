use std::collections::HashMap;
use thiserror::Error;

use serde::{Deserialize, Serialize};

use crate::{
    Building, BuildingType, Income, MapDefinition, MapPos, Matrix, PlayerId, Terrain, Unit,
    UnitType, helpers::parse_position,
};

pub struct UnknownTerrain(pub String);
impl TryFrom<&String> for Terrain {
    type Error = UnknownTerrain;
    fn try_from(value: &String) -> Result<Self, Self::Error> {
        match value.trim() {
            "p" => Ok(Terrain::Plain),
            "r" => Ok(Terrain::Road),
            "m" => Ok(Terrain::Mountain),
            //"b" => Ok(Terrain::Bridge),
            "B" => Ok(Terrain::Beach),
            //"w" => Ok(Terrain::Wall),
            "f" => Ok(Terrain::Forest),
            "s" => Ok(Terrain::Sea),
            // "b" => Ok(Terrain::Beach),
            // "rv" => Ok(Terrain::River),
            // "w" => Ok(Terrain::Wall),
            // "bw" => Ok(Terrain::BreakableWall(false)),
            // "bwd" => Ok(Terrain::BreakableWall(true)),
            value => Err(UnknownTerrain(value.into())),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct BuildingFile {
    #[serde(default)]
    pub owner: PlayerId,
    pub income: Option<Income>,
    #[serde(rename = "type")]
    pub build_type: BuildingType,
}

impl From<BuildingFile> for Building {
    fn from(value: BuildingFile) -> Self {
        Self {
            owner: value.owner,
            income: value.income.unwrap_or(1000),
            build_type: value.build_type,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct UnitFile {
    owner: u8,
    health: Option<u8>,
    #[serde(rename = "type")]
    unit_type: UnitType,
    action_done: Option<bool>,
}

impl From<UnitFile> for Unit {
    fn from(value: UnitFile) -> Self {
        Self {
            owner: value.owner,
            health: value.health.unwrap_or(100),
            unit_type: value.unit_type,
            action_done: value.action_done.unwrap_or(false),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct MapFile {
    width: usize,
    height: usize,
    terrain: Vec<Vec<String>>,
    #[serde(default)]
    buildings: HashMap<String, BuildingFile>,
    #[serde(default)]
    units: HashMap<String, UnitFile>,
}

enum MapFileVersion {
    Current(MapFile),
}

impl<'de> Deserialize<'de> for MapFileVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let value = toml::Value::deserialize(deserializer)?;

        let version = value
            .get("version")
            .and_then(|v| v.as_integer())
            .ok_or_else(|| {
                serde::de::Error::custom("field version is mandatory, and must be a number")
            })?;

        match version {
            1 => {
                let cfg: MapFile = value.try_into().map_err(serde::de::Error::custom)?;
                Ok(Self::Current(cfg))
            }
            other => Err(serde::de::Error::custom(format!(
                "File version unsuported: {other}"
            ))),
        }
    }
}

impl TryFrom<MapFile> for MapDefinition {
    type Error = MapLoaderError;
    fn try_from(value: MapFile) -> Result<Self, MapLoaderError> {
        let mut terrain: Matrix<Terrain> = Matrix::default(value.width, value.height);
        let mut buildings: Vec<(MapPos, Building)> = Vec::with_capacity(value.buildings.len());
        let mut units: Vec<(MapPos, Unit)> = Vec::with_capacity(value.units.len());
        if value.terrain.len() != value.height {
            return Err(MapLoaderError::ParseError(format!(
                "Invalid terrain height {}, it doesn't match the property height {}",
                value.terrain.len(),
                value.height
            )));
        }

        for (idy, terrain_row) in value.terrain.iter().enumerate() {
            if terrain_row.len() != value.width {
                return Err(MapLoaderError::ParseError(format!(
                    "Invalid terrain width {} at row {idy}, it doesn't match the property width {}",
                    terrain_row.len(),
                    value.width
                )));
            }
            for (idx, terrain_cell) in terrain_row.iter().enumerate() {
                let Ok(terrain_cell) = terrain_cell.try_into() else {
                    return Err(MapLoaderError::ParseError(format!(
                        "Unknown terrain type {}",
                        terrain_cell
                    )));
                };
                terrain[(idx, idy)] = terrain_cell;
            }
        }

        for (pos, building) in value.buildings.into_iter() {
            let Some(map_pos) = parse_position(&pos) else {
                return Err(MapLoaderError::ParseError(format!(
                    "Invalid coord in units: {pos}"
                )));
            };
            if map_pos.0 > value.width || map_pos.1 > value.height {
                return Err(MapLoaderError::ParseError(format!(
                    "Invalid coords {:?}, they are bigger than ({},{})",
                    map_pos, value.width, value.height
                )));
            }
            buildings.push((map_pos, building.into()));
        }

        for (pos, unit) in value.units.into_iter() {
            let Some(map_pos) = parse_position(&pos) else {
                return Err(MapLoaderError::ParseError(format!(
                    "Invalid coord in units: {pos}"
                )));
            };
            if map_pos.0 > value.width || map_pos.1 > value.height {
                return Err(MapLoaderError::ParseError(format!(
                    "Invalid coords {:?}, they are bigger than ({},{})",
                    map_pos, value.width, value.height
                )));
            }
            units.push((map_pos, unit.into()));
        }
        Ok(Self {
            terrain,
            units: HashMap::from_iter(units),
            buildings: HashMap::from_iter(buildings),
        })
    }
}

#[derive(Debug, Error)]
pub enum MapLoaderError {
    #[error("Could not read file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid map format: {0}")]
    ParseError(String),
}

impl MapDefinition {
    pub fn parse(content: &str) -> Result<Self, MapLoaderError> {
        let file_parsed = toml::from_str(content)
            .map_err(|err| MapLoaderError::ParseError(format!("Invalid file format: {err}")))?;
        match file_parsed {
            MapFileVersion::Current(map_file) => map_file.try_into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_map() {
        let data = "version=1
        width=1
        height=1
        terrain=[[\"p\"]]";

        let res = MapDefinition::parse(data);
        println!("return {:?}", res);
        assert!(res.is_ok());
        assert_eq!(res.unwrap().terrain[(0, 0)], Terrain::Plain);
    }

    #[test]
    fn test_map_with_units() {
        let data = "version=1
            width=1
            height=2
            terrain = [
                [\"p\"],
                [\"p\"],
            ]
            [units]
            1x1 = {type=\"infantry\", owner=1, action_done=true}
            1x2 = {type=\"mech\", owner=2, health=50}
            ";

        let map = MapDefinition::parse(data);
        println!("Map: {:?}", map);
        assert!(map.is_ok());
        let map = map.unwrap();
        assert_eq!(
            map.units[&(0, 0)],
            Unit {
                owner: 1,
                health: 100,
                unit_type: UnitType::Infantry,
                action_done: true
            }
        );
        assert_eq!(
            map.units[&(0, 1)],
            Unit {
                owner: 2,
                health: 50,
                unit_type: UnitType::Mech,
                action_done: false
            }
        );
    }
}
