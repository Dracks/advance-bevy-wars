use serde::Deserialize;
use thiserror::Error;

use super::UnitDefinition;

#[derive(Debug)]
enum UnitDefinitionVersion {
    Current(UnitDefinition),
}
impl<'de> Deserialize<'de> for UnitDefinitionVersion {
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
                let cfg: UnitDefinition = value.try_into().map_err(serde::de::Error::custom)?;
                Ok(Self::Current(cfg))
            }
            other => Err(serde::de::Error::custom(format!(
                "File version unsupported: {other}"
            ))),
        }
    }
}

#[derive(Debug, Error)]
pub enum UnitDefLoaderError {
    #[error("Could not read file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid map format: {0}")]
    ParseError(String),
}

impl UnitDefinition {
    pub fn parse(content: &str) -> Result<UnitDefinition, UnitDefLoaderError> {
        let file_parsed = toml::from_str(content)
            .map_err(|err| UnitDefLoaderError::ParseError(format!("Invalid file format: {err}")))?;

        match file_parsed {
            UnitDefinitionVersion::Current(unit_definition) => Ok(unit_definition),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ActionType;

    use super::*;

    #[test]
    fn test_load_infantery() {
        let data = include_str!("../../resources/infantry.abwu");
        let unit = UnitDefinition::parse(data).expect("Parsing ok");
        assert_eq!(unit.movement.cost(&crate::Terrain::Plain), Some(10));
        assert_eq!(unit.movement.cost(&crate::Terrain::Mountain), Some(20));
        assert_eq!(unit.actions.len(), 3);
        assert_eq!(unit.actions[0].phase, 1);
        let ActionType::Movement(ref mov_def) = unit.actions[0].action else {
            assert!(false);
            return;
        };
        assert_eq!(mov_def.points, 100);
    }
}
