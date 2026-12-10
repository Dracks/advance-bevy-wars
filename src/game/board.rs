use bevy::prelude::*;

use crate::{
    game::{
        BoardLoad, GameWorld, LoadGame, UnitInfo,
        map::{Map, MapAssetLoader},
        unit::{UnitAssetLoader, UnitDefAsset},
    },
    interactive::{BoardPos, HealthComp, Owner},
    ui::movement::{ActionDone, Movement},
};

use abw_files::*;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Board::default())
            .init_asset::<Map>()
            .init_asset_loader::<MapAssetLoader>()
            .init_asset::<UnitDefAsset>()
            .init_asset_loader::<UnitAssetLoader>()
            .add_systems(
                OnEnter(BoardLoad::Complete),
                (
                    GameWorld::spawn,
                    Board::create_board,
                    Board::spawn_buildings,
                    Board::spawn_units,
                )
                    .chain(),
            );
    }
}

#[derive(Resource)]
pub struct Board {
    terrain: Matrix<Terrain>,
    size: (usize, usize),
}

#[derive(Component)]
pub struct BuildingComponent(pub BuildingType);

#[derive(Component)]
pub struct UnitComponent(pub UnitDefinition);

impl Default for Board {
    fn default() -> Self {
        Self::new(&MapDefinition::empty().into())
    }
}

impl Board {
    fn new(map: &Map) -> Self {
        Self {
            size: map.get_size(),
            terrain: map.into(),
        }
    }
    pub fn get_size(&self) -> (usize, usize) {
        self.size
    }

    pub fn get(&self, pos: &UVec2) -> Option<&Terrain> {
        let x = pos.x as usize;
        let y = pos.y as usize;
        if x >= self.size.0 || y >= self.size.1 {
            return None;
        }
        self.terrain.get(x, y)
    }

    pub fn get_terrain(&self) -> &Matrix<Terrain> {
        &self.terrain
    }

    pub fn create_board(
        mut commands: Commands,
        assets: Res<AssetServer>,
        maps: Res<Assets<Map>>,
        loaded_map: Res<LoadGame>,
    ) {
        let map_handler = assets.load::<Map>(loaded_map.get_map_name());
        bevy::log::info!(
            "Loaded map: {} {:?}",
            loaded_map.get_map_name(),
            map_handler
        );
        let map = maps.get(&map_handler);
        let Some(map) = map else {
            bevy::log::error!("Map not correctly loaded");
            return;
        };
        let board = Board::new(&map);
        commands.insert_resource(board);
    }

    pub fn spawn_units(
        mut commands: Commands,
        assets: Res<AssetServer>,
        maps: Res<Assets<Map>>,
        game_world: Single<Entity, With<GameWorld>>,
        loaded_map: Res<LoadGame>,
        units_info: Res<UnitInfo>,
    ) {
        let units = match *loaded_map {
            LoadGame::FromMap(ref map_name) => {
                let map_handler = assets.load::<Map>(map_name);
                let map = maps.get(&map_handler);
                let Some(map) = map else {
                    bevy::log::error!("Map not correctly loaded");
                    return;
                };
                map.units()
            }
            LoadGame::RestoreGame(ref game) => &game.units.clone(),
        };

        for (pos, unit) in units.iter() {
            let board_position = BoardPos::from(*pos);
            let Some(unit_definition) = units_info.get(&unit.unit_type) else {
                bevy::log::error!("Unit type {:?} not found on definitions", unit.unit_type);
                continue;
            };

            let mut unit_entity = commands.spawn((
                ChildOf(*game_world),
                UnitComponent(unit_definition.clone()),
                Movement::from(unit_definition),
                Owner(unit.owner),
                HealthComp(unit.health),
                board_position,
            ));
            if unit.action_done {
                unit_entity.insert(ActionDone);
            }
        }
    }

    pub fn spawn_buildings(
        mut commands: Commands,
        assets: Res<AssetServer>,
        maps: Res<Assets<Map>>,
        game_world: Single<Entity, With<GameWorld>>,
        loaded_map: Res<LoadGame>,
    ) {
        let map_handler = assets.load::<Map>(loaded_map.get_map_name());
        let map = maps.get(&map_handler);
        let Some(map) = map else {
            bevy::log::error!("Map not correctly loaded");
            return;
        };

        let buildings = match *loaded_map {
            LoadGame::FromMap(_) => map.buildings().clone(),
            LoadGame::RestoreGame(ref game) => {
                let mut buildings = map.buildings().clone();
                for (pos, owner) in game.buildings.iter() {
                    let Some(ref mut building) = buildings.get_mut(pos) else {
                        bevy::log::warn!(
                            "Ignoring building owner, because was not found on {:?}",
                            pos
                        );
                        continue;
                    };
                    building.owner = *owner;
                }
                buildings
            }
        };

        let buildings_batch: Vec<_> = buildings
            .iter()
            .map(|(pos, building)| {
                let board_position = BoardPos::from(*pos);
                (
                    ChildOf(*game_world),
                    BuildingComponent(building.build_type),
                    // Capturable::new(20),
                    Owner(building.owner),
                    board_position,
                )
            })
            .collect();

        commands.spawn_batch(buildings_batch);
    }
}
