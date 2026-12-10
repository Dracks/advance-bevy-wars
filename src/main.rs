use bevy::prelude::*;
use bevy_flair::FlairPlugin;
use clap::Parser;

mod animations;
mod assets;
mod cli;
mod game;
mod interactive;
mod menus;
mod ui;

use crate::{
    cli::Cli,
    game::{GamePlugin, ShowBoard},
    menus::MenusPlugin,
};

#[derive(States, Clone, PartialEq, Eq, Hash, Debug, Default)]
pub enum GameState {
    #[default]
    Menus,
    InGame,
    InEditor,
}

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Advance Bevy Wars".into(),
                ..default()
            }),
            ..default()
        }),
        FlairPlugin,
    ))
    .init_state::<GameState>()
    .add_computed_state::<ShowBoard>()
    .add_plugins((
        GamePlugin,
        crate::ui::UiPlugin,
        crate::animations::AnimationPlugin,
        MenusPlugin,
    ))
    .add_systems(Startup, setup);

    let cli = Cli::parse();
    if let Err(err) = cli.apply(&mut app) {
        bevy::log::error!(
            "Error with cli parameters, app will continue ignoring them: {:?}",
            err
        );
    };

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, Transform::default()));
}
