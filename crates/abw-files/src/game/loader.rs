use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::map::loader::UnitFile;
use crate::{Game, Player, PlayerId, helpers::parse_position};
use crate::{MapPos, Unit};

enum GameFileVersion {
    Current(GameFile),
}

impl<'de> Deserialize<'de> for GameFileVersion {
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
                let cfg: GameFile = value.try_into().map_err(serde::de::Error::custom)?;
                Ok(Self::Current(cfg))
            }
            other => Err(serde::de::Error::custom(format!(
                "File version unsuported: {other}"
            ))),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct GameFile {
    map: String,
    players: Vec<Player>,
    #[serde(default)]
    units: HashMap<String, UnitFile>,
    #[serde(default)]
    buildings: HashMap<String, PlayerId>,
    current_player: PlayerId,
}

impl TryFrom<GameFile> for Game {
    type Error = GameLoaderError;
    fn try_from(value: GameFile) -> Result<Self, Self::Error> {
        let units = match value
            .units
            .into_iter()
            .map(|(key, unit)| {
                let position: MapPos = parse_position(&key).ok_or(GameLoaderError::ParseError(
                    format!("Invalid coordinates {key} for unit"),
                ))?;
                let unit: Unit = Unit::from(unit);
                Ok((position, unit))
            })
            .collect()
        {
            Ok(data) => data,
            Err(err) => return Err(err),
        };
        let buildings = match value
            .buildings
            .into_iter()
            .map(|(key, owner)| {
                Ok((
                    parse_position(&key).ok_or(GameLoaderError::ParseError(format!(
                        "Invalid coords {key} for building"
                    )))?,
                    owner,
                ))
            })
            .collect()
        {
            Ok(data) => data,
            Err(err) => return Err(err),
        };

        Ok(Self {
            map: value.map,
            units,
            players: value.players,
            buildings,
            current_player: value.current_player,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GameLoaderError {
    #[error("Could not read file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid map format: {0}")]
    ParseError(String),
}
impl Game {
    pub fn parse(content: &str) -> Result<Game, GameLoaderError> {
        let file_parsed = toml::from_str(content)
            .map_err(|err| GameLoaderError::ParseError(format!("Invalid file format: {err}")))?;

        match file_parsed {
            GameFileVersion::Current(game) => game.try_into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::UnitType;

    use super::*;

    #[test]
    fn load_basic_v1_game() {
        let data = "version=1
        map=\"Some map\"
        current_player=1
        players=[
            {id=1, money=100},
            {id=2, money=300},
        ]
        [units]
        1x2={type=\"infantry\", health=50, owner=1}

        [buildings]
        2x1=2
        2x2=1
        ";

        let res = Game::parse(data);
        println!("return {:?}", res);
        assert!(res.is_ok());
        let game = res.unwrap();
        assert_eq!(game.current_player, 1);
        assert_eq!(game.players.len(), 2);
        let unit = game.units.get(&(0, 1)).unwrap();
        assert_eq!(unit.owner, 1);
        assert_eq!(unit.unit_type, UnitType::Infantry);
        assert_eq!(unit.health, 50);

        assert_eq!(game.buildings[&(1, 0)], 2);
        assert_eq!(game.buildings[&(1, 1)], 1);
    }
}
