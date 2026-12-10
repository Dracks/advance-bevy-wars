use bevy::{picking::hover::Hovered, platform::collections::HashSet, prelude::*, ui_widgets};
use bevy_flair::prelude::*;

mod board;
pub mod color;
pub mod direction;
pub mod movement;
pub mod player;
mod terrain;
pub mod tools;

use board::UiBoardPlugin;
pub use tools::ui_button;

use crate::{
    GameState,
    animations::{AnimationIndices, AnimationTimer},
    assets::FileAssets,
    game::{Board, BoardLoad, BuildingComponent, Captured, EndTurn, ShowBoard, UnitComponent},
    interactive::BoardPos,
    ui::{
        color::ObjectColorsPlugin, movement::UiMovementPlugin, player::UiPlayerPlugin,
        terrain::UiTerrainPlugin,
    },
};

pub struct UiPlugin;

#[derive(Message)]
pub struct HoverCell {
    cell: UVec2,
}

#[derive(Message, PartialEq, Eq, Debug)]
pub enum InputAction {
    Move(IVec2),
    PrimaryAction,
    CancelAction,
}

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InGame), setup_game_ui)
            .add_plugins(ObjectColorsPlugin)
            .add_plugins(UiTerrainPlugin)
            .add_plugins(UiPlayerPlugin)
            .add_plugins(UiMovementPlugin)
            .add_plugins(UiBoardPlugin)
            .add_systems(Update, update_game_ui.run_if(in_state(BoardLoad::Complete)))
            .add_systems(
                Update,
                (input_mouse_cursor, follow_cursor, input_keyboard).run_if(in_state(ShowBoard)),
            )
            .insert_resource(KeyboardConfig::default())
            .add_message::<InputAction>()
            .add_message::<HoverCell>();
    }
}

#[derive(Component, Default)]
pub struct Cursor {
    pub position: UVec2,
}

fn input_mouse_cursor(
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    board: Res<Board>,
    game_cursor: Single<&Cursor>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut input_writer: MessageWriter<InputAction>,
    // mut hover: MessageWriter<HoverCell>,
) {
    let Ok(window) = windows.single() else {
        bevy::log::error!("No window found");
        return;
    };
    let Ok((camera, camera_transform)) = camera_q.single() else {
        bevy::log::error!("No camera found");
        return;
    };

    if let Some(cursor) = window.cursor_position()
        && let Ok(position) = camera.viewport_to_world_2d(camera_transform, cursor)
    {
        // bevy::log::info!("Position: {:?}", position);
        let coord_x = ((position.x as i32) + 16) / 32;
        let coord_y = ((position.y as i32) + 16) / 32;
        if coord_x < 0 || coord_y < 0 {
            return;
        }
        let board_size = board.get_size();
        if coord_x >= board_size.0 as i32 || coord_y >= board_size.1 as i32 {
            return;
        }
        let current = game_cursor.position.as_ivec2();
        let new = ivec2(coord_x, coord_y);

        input_writer.write(InputAction::Move(new - current));
    }

    if mouse_buttons.just_pressed(MouseButton::Left) {
        input_writer.write(InputAction::PrimaryAction);
    }
}

#[derive(Resource)]
pub struct KeyboardConfig {
    up: HashSet<KeyCode>,
    down: HashSet<KeyCode>,
    left: HashSet<KeyCode>,
    right: HashSet<KeyCode>,
    ok: HashSet<KeyCode>,
    cancel: HashSet<KeyCode>,
}

fn just_pressed_key<T>(
    input: &ButtonInput<KeyCode>,
    options: &HashSet<KeyCode>,
    action: T,
) -> Option<T> {
    if input.any_just_pressed(options.iter().cloned()) {
        return Some(action);
    }
    None
}

impl Default for KeyboardConfig {
    fn default() -> Self {
        Self {
            up: HashSet::from_iter([KeyCode::ArrowUp]),
            down: HashSet::from([KeyCode::ArrowDown]),
            left: HashSet::from_iter([KeyCode::ArrowLeft]),
            right: HashSet::from_iter([KeyCode::ArrowRight]),
            ok: HashSet::from_iter([KeyCode::Enter]),
            cancel: HashSet::from_iter([KeyCode::Escape]),
        }
    }
}

fn input_keyboard(
    keyboard_config: Res<KeyboardConfig>,
    input: Res<ButtonInput<KeyCode>>,
    mut input_writer: MessageWriter<InputAction>,
) {
    let movement = [
        just_pressed_key(&input, &keyboard_config.up, IVec2::Y),
        just_pressed_key(&input, &keyboard_config.down, -IVec2::Y),
        just_pressed_key(&input, &keyboard_config.left, -IVec2::X),
        just_pressed_key(&input, &keyboard_config.right, IVec2::X),
    ]
    .iter()
    .flatten()
    .sum();
    if movement != IVec2::ZERO {
        input_writer.write(InputAction::Move(movement));
    }
    if input.any_just_pressed(keyboard_config.ok.iter().cloned()) {
        input_writer.write(InputAction::PrimaryAction);
    }
    if input.any_just_pressed(keyboard_config.cancel.iter().cloned()) {
        input_writer.write(InputAction::CancelAction);
    }
}

fn follow_cursor(
    mut game_cursor: Single<(&mut Transform, &mut Cursor)>,
    mut input_reader: MessageReader<InputAction>,
    mut hover: MessageWriter<HoverCell>,
    board: Res<Board>,
) {
    for input in input_reader.read() {
        let InputAction::Move(diff) = input else {
            continue;
        };
        let new_pos = game_cursor.1.position.as_ivec2() + diff;
        let board_size = board.get_size();
        let board_ivec2 = ivec2(board_size.0 as i32, board_size.1 as i32);
        let helper = BoardPos::from(new_pos.min(board_ivec2).max(IVec2::ZERO));

        game_cursor.0.translation = helper.get_screen_pos(0).with_z(game_cursor.0.translation.z);
        game_cursor.1.position = helper.0;
        hover.write(HoverCell { cell: helper.0 });
    }
}

#[derive(Component, Clone, Default)]
struct TileInfo;

#[derive(Component, Clone, Default)]
enum CellInfoData {
    #[default]
    Coords,
    Terrain,
    Building,
    CaptureBuilding,
    Unit,
}

fn setup_game_ui(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let cursor_img = assets.load(FileAssets::ImagesGameCursorHud36X36Png.path());
    let layout = TextureAtlasLayout::from_grid(UVec2::splat(36), 9, 1, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);
    let animation_indices = AnimationIndices::new(0, 8);

    commands.spawn((
        Cursor::default(),
        Sprite::from_atlas_image(
            cursor_img,
            TextureAtlas {
                layout: texture_atlas_layout,
                index: 1,
            },
        ),
        DespawnOnExit::<GameState>(GameState::InGame),
        Transform::from_translation(Vec3::Z * 4.),
        AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
        animation_indices,
    ));

    commands.spawn_scene(bsn! {
        Styled::StyleSheet({FileAssets::MenuStyleUiCss.path()})
        Node
        Name::new("tile-info")
        ClassList::new("vertical_panel panel")
        TileInfo
        DespawnOnExit::<GameState>(GameState::InGame)
        Children[
            Text::new("(0,0)")
            CellInfoData::Coords
            --
            Text::new("Plain")
            CellInfoData::Terrain
            --
            Visibility::Hidden
            CellInfoData::Building
            --
            Visibility::Hidden
            CellInfoData::CaptureBuilding
            --
            Visibility::Hidden
            CellInfoData::Unit
        ]
    });

    commands.spawn_scene(bsn! {
        Styled::StyleSheet({FileAssets::MenuStyleUiCss.path()})
        Node
        Name::new("finish-turn")
        ClassList::new("vertical_panel panel")
        DespawnOnExit::<GameState>(GameState::InGame)
        Children[
            ui_widgets::Button
            Hovered
            ClassList::new("button")
            Node
            Children[Text::new("End turn")]
            on(|_: On<ui_widgets::Activate>, mut end_turn_writer: MessageWriter<EndTurn>|{
                end_turn_writer.write(EndTurn{});
            })
            --
            ui_widgets::Button
            Hovered
            ClassList::new("button")
            Node
            Children[Text::new("Exit")]
        ]
    });
}

fn update_game_ui(
    mut commands: Commands,
    ui_items: Query<(Entity, &CellInfoData)>,
    mut hover_reader: MessageReader<HoverCell>,
    buildings: Query<(&BoardPos, &BuildingComponent, Option<&Captured>)>,
    units: Query<(&BoardPos, &UnitComponent)>,
    board: Res<Board>,
) {
    for msg in hover_reader.read() {
        for (entity, cell) in ui_items.iter() {
            let mut entity_cmd = commands.entity(entity);
            let building_result = buildings.iter().find(|(pos, _, _)| ***pos == msg.cell);
            let unit_result = units.iter().find(|(pos, _)| msg.cell == ***pos);
            match cell {
                CellInfoData::Coords => {
                    entity_cmd.insert(Text::new(format!("{}", msg.cell)));
                }
                CellInfoData::Terrain => {
                    if let Some(terrain) = board.get(&msg.cell) {
                        entity_cmd.insert(Text::new(format!("{:?}", terrain)));
                    }
                }
                CellInfoData::Building => {
                    match building_result {
                        Some((_, building, _)) => entity_cmd
                            .insert(Text::new(format!("{:?}\n", building.0)))
                            .insert(Visibility::Inherited),
                        None => entity_cmd.insert(Visibility::Hidden),
                    };
                }
                CellInfoData::CaptureBuilding => {
                    match building_result.map(|(_, _, capture)| capture).flatten() {
                        Some(capture) => entity_cmd
                            .insert(Text::new(format!("Captured points: {}", capture.0)))
                            .insert(Visibility::Inherited),
                        None => entity_cmd.insert(Visibility::Hidden),
                    };
                }
                CellInfoData::Unit => {
                    match unit_result {
                        Some((_, unit)) => entity_cmd
                            .insert(Text::new(format!("{:?}", unit.0.unit_type)))
                            .insert(Visibility::Inherited),
                        None => entity_cmd.insert(Visibility::Hidden),
                    };
                }
            };
        }
    }
}
