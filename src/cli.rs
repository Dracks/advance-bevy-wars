use abw_files::Game;
use anyhow::Context;
use bevy::{app::App, state::app::AppExtStates};
use clap::{Parser, Subcommand};

use crate::{GameState, game::LoadGame};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub(super) struct Cli {
    #[command(subcommand)]
    pub command: Option<CliCommands>,
}

#[derive(Subcommand)]
pub enum CliCommands {
    Start,

    RunGame { game_file: String },
}

impl Cli {
    pub fn apply(&self, app: &mut App) -> anyhow::Result<()> {
        if let Some(ref command) = self.command {
            match command {
                CliCommands::RunGame { game_file } => {
                    let game_contents =
                        std::fs::read_to_string(game_file).context("Loading the file")?;
                    let game = Game::parse(game_contents.as_str())
                        .context("Error parsing the game file")?;
                    app.insert_resource(LoadGame::RestoreGame(game));
                    app.insert_state(GameState::InGame);
                }
                CliCommands::Start => {
                    bevy::log::info!("Starting game as usual, no need to use start command");
                }
            }
        }
        Ok(())
    }
}
