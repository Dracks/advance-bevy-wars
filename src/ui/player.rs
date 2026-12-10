use bevy::prelude::*;
use bevy_flair::prelude::*;

use crate::{
    GameState,
    assets::FileAssets,
    game::{BoardLoad, CurrentPlayer, Player},
    ui::color::PlayerColors,
};

pub struct UiPlayerPlugin;

impl Plugin for UiPlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(BoardLoad::Complete),
            spawn_players_panel.after(Player::spawn),
        );
    }
}

fn spawn_players_panel(
    mut commands: Commands,
    players: Query<(&Player, Option<&CurrentPlayer>)>,
    colors: Res<PlayerColors>,
) {
    let entity = commands
        .spawn_scene(bsn! {
            DespawnOnExit<GameState>(GameState::InGame)
            Styled::StyleSheet({FileAssets::MenuStyleUiCss.path()})
            Node
            Name("players")
            ClassList::new("vertical_panel panel")
        })
        .id();

    for (player, current) in players {
        let player_id = player.id.to_string();
        let player_name = format!("Player {}", player.id);
        let current_str = if current.is_some() { "[X]" } else { "[ ]" };
        let money_str = format!(" {} €", player.money);
        let color = colors.get(player.id).clone();
        commands.spawn_scene(bsn! {
            ChildOf(entity)
            Node
            Children[
                Node{
                    width: px(32),
                    height: px(32),
                }
                BackgroundColor(color)
                --
                Text::new(current_str)
                --
                Text::new(player_id)
                --
                Text::new(player_name)
                --
                Text::new(money_str)
            ]
        });
    }
}
