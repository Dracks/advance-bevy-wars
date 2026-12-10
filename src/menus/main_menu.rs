use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bevy_flair::prelude::*;

use crate::{GameState, assets::FileAssets, game::LoadGame, menus::Menus, ui::ui_button};

pub fn spawn_main_menu() -> impl Scene {
    let css = FileAssets::MenuStyleMenuCss.path();
    bsn! {
        Node
        Styled::StyleSheet(css)
        DespawnOnExit<Menus>(Menus::MainMenu)
        Children[

                Text::new("Bevy Advance Wars")
                Name::new("title")
            --

                Node::default()
                ClassList::new("vertical_panel")
                Children[

                        @ui_button("New Game")
                        on(go_to_game)
        --


                    @ui_button("Editor")
                        on(go_to_editor)
                    --


                    @ui_button("Exit")
                        on(exit_game)
                ]

        ]
    }
}

fn go_to_game(_: On<Activate>, mut state: ResMut<NextState<GameState>>, mut commands: Commands) {
    commands.insert_resource(LoadGame::default());
    state.set(GameState::InGame)
}
fn go_to_editor(_: On<Activate>, mut state: ResMut<NextState<GameState>>) {
    state.set(GameState::InEditor)
}
fn exit_game(_: On<Activate>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}
