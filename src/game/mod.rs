use std::{
    collections::{BTreeMap, HashMap},
    ops::Bound::{Excluded, Unbounded},
};

use abw_files::{PlayerId, UnitDefinition, UnitType};
use bevy::prelude::*;

use crate::{
    GameState,
    game::{board::BoardPlugin, loading::GameLoadingPlugin, unit::UnitDefAsset},
};

mod board;
mod building;
mod loading;
mod map;
mod unit;

pub use building::Captured;
pub use loading::{BoardLoad, LoadGame, ShowBoard};
pub use map::Map;
// Todo: Move unit component to unit module
pub use board::{Board, BuildingComponent, UnitComponent};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((GameLoadingPlugin, BoardPlugin));
        app.add_systems(
            OnEnter(BoardLoad::Complete),
            Player::spawn.run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            Update,
            Player::handle_next_turn.run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            Update,
            UnitInfo::on_unit_asset_loaded.run_if(in_state(GameState::InGame)),
        )
        .insert_resource(UnitInfo::default())
        .add_message::<EndTurn>()
        .add_message::<ExecuteAction>();
    }
}

#[derive(Component)]
pub struct GameWorld;

impl GameWorld {
    fn spawn(mut commands: Commands) {
        commands.spawn((
            GameWorld,
            Visibility::Inherited,
            Transform::IDENTITY,
            DespawnOnExit(GameState::InGame),
        ));
    }
}

#[derive(Component)]
pub struct Player {
    pub id: PlayerId,
    pub money: u32,
}

impl From<&abw_files::Player> for Player {
    fn from(value: &abw_files::Player) -> Self {
        Self {
            id: value.id(),
            money: value.money(),
        }
    }
}

#[derive(Message)]
pub struct EndTurn;

#[derive(Component)]
pub struct CurrentPlayer;

impl Player {
    pub fn spawn(mut commands: Commands, game: Res<LoadGame>) {
        let (players, current) = match *game {
            LoadGame::FromMap(_) => (
                vec![
                    abw_files::Player::new(1, 1000),
                    abw_files::Player::new(2, 1000),
                ],
                1,
            ),
            LoadGame::RestoreGame(ref game) => (game.players.clone(), game.current_player),
        };
        for player in players {
            let mut entity = commands.spawn(Player::from(&player));

            if player.id() == current {
                entity.insert(CurrentPlayer);
            }
        }
    }

    pub fn handle_next_turn(
        mut commands: Commands,
        mut end_turn_msg_rdr: MessageReader<EndTurn>,
        players_query: Query<(Entity, &Player)>,
        current_player_info: Single<(Entity, &Player), With<CurrentPlayer>>,
    ) {
        for _ in end_turn_msg_rdr.read() {
            let mut list_players: BTreeMap<_, _> = players_query
                .iter()
                .map(|(entity, player)| (player.id, entity))
                .collect();
            commands
                .entity(current_player_info.0)
                .remove::<CurrentPlayer>();
            let current_player = current_player_info.1.id;
            if current_player == 0 {
                bevy::log::warn!("Current player not found, defaulting to first one");
            }

            let mut continue_range = list_players.range((Excluded(current_player), Unbounded));
            let next_player_entity = match continue_range.next() {
                Some((_, entity)) => Some(*entity),
                None => list_players.pop_first().map(|data| data.1),
            };

            if let Some(entity) = next_player_entity {
                commands.entity(entity).insert(CurrentPlayer);
            } else {
                bevy::log::error!("Cannot find the next player in the turn, aborting");
            }
        }
    }
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct UnitInfo(HashMap<UnitType, UnitDefinition>);

impl UnitInfo {
    fn on_unit_asset_loaded(
        mut events: MessageReader<AssetEvent<UnitDefAsset>>,
        units_def: Res<Assets<UnitDefAsset>>,
        mut units_info: ResMut<UnitInfo>,
    ) {
        for event in events.read() {
            let AssetEvent::LoadedWithDependencies { id } = event else {
                continue;
            };
            let Some(unit_definition) = units_def.get(*id) else {
                bevy::log::error!("Resource that was loaded, was not found!");
                return;
            };
            let _ = (**units_info).insert(unit_definition.unit_type, unit_definition.into());
        }
    }
}

#[derive(Message)]
pub enum ExecuteAction {
    // Select(UVec2)
    // MoveUnit(UVec2)
    Capture(UVec2),
}
