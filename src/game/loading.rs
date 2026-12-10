use bevy::prelude::*;

use abw_files::Game;

use bevy_flair::style::components::Styled;
use ui_helpers::prelude::{LoadingPlugin, *};

use crate::{GameState, assets::FileAssets, game::Map};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ShowBoard;

impl ComputedStates for ShowBoard {
    type SourceStates = Option<GameState>;

    fn compute(sources: Self::SourceStates) -> Option<Self> {
        match sources {
            Some(GameState::InGame) => Some(ShowBoard),
            Some(GameState::InEditor) => Some(ShowBoard),
            _ => None,
        }
    }
}

pub struct GameLoadingPlugin;

#[derive(Resource, Debug, Clone)]
pub enum LoadGame {
    FromMap(String),
    RestoreGame(Game),
}

impl LoadGame {
    pub fn get_map_name(&self) -> String {
        match self {
            LoadGame::FromMap(map) => map.clone(),
            LoadGame::RestoreGame(game) => game.map.clone(),
        }
    }
}

impl Default for LoadGame {
    fn default() -> Self {
        LoadGame::FromMap(FileAssets::MapsMapTestAbwm.path().to_string())
    }
}

#[derive(SubStates, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[source(ShowBoard = ShowBoard)]
pub enum BoardLoad {
    #[default]
    Loading,
    // TODO: Compute loaded information
    // Process
    Complete,
}

impl Plugin for GameLoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<BoardLoad>()
            .add_plugins(LoadingPlugin::<BoardLoad>::new())
            .add_systems(OnEnter(BoardLoad::Loading), spawn_loading);
    }
}

fn spawn_loading(mut commands: Commands, assets: Res<AssetServer>, load_game: Res<LoadGame>) {
    bevy::log::info!("Spawn loading {}", load_game.get_map_name());
    let map_loader = assets.load::<Map>(load_game.get_map_name());

    bevy::log::warn!("I don' know: {:?}", map_loader);
    let loading = LoadFiles::from_duration(0.1).with_assets(vec![
        map_loader.into(),
        assets
            .load::<Image>(FileAssets::ImagesGameTerrainPng.path())
            .into(),
        assets.load_folder("units").into(),
    ]);

    commands.insert_resource(loading);
    commands.spawn_scene(bsn! {
        Styled::StyleSheet({FileAssets::MenuStyleMenuCss.path()})
        Node::default()
        Name::new("loading_screen")
        Loading::<BoardLoad>::new(BoardLoad::Complete)
        DespawnOnExit<BoardLoad>(BoardLoad::Loading)
        Children[
            Text::new("Loading...")
            Node {
                margin: UiRect::bottom(Val::Px(30.0))
            }
        ]
    });
}
