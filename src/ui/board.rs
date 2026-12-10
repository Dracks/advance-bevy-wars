use std::collections::{HashMap, HashSet};

use crate::{
    assets::FileAssets,
    game::{Board, BoardLoad, BuildingComponent, GameWorld, ShowBoard, UnitComponent},
    interactive::BoardPos,
    ui::{direction::Direction, terrain::build_auto_tiler},
};
use abw_files::{BuildingType, Matrix, Terrain, UnitType};
use auto_tiler::{AutoTiler, BoardTrait, Neighbor};
use bevy::prelude::*;

#[derive(Resource)]
pub struct Tiler(pub AutoTiler<Terrain, UVec2>);

pub struct UiBoardPlugin;

impl Plugin for UiBoardPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Tiler(build_auto_tiler()))
            .add_observer(Self::on_unit_added)
            .add_observer(Self::on_building_added)
            .add_systems(
                OnEnter(BoardLoad::Complete),
                center_camera.after(Board::create_board),
            )
            .add_systems(
                OnEnter(BoardLoad::Complete),
                Self::spawn_terrain.after(Board::create_board),
            );
    }
}

impl UiBoardPlugin {
    pub fn spawn_terrain(
        mut commands: Commands,
        assets: Res<AssetServer>,
        game_world: Single<Entity, With<GameWorld>>,
        auto_tiler: Res<Tiler>,
        mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
        board: Res<Board>,
    ) {
        let auto_tiler: &AutoTiler<Terrain, UVec2> = &auto_tiler.0;
        let helper = TileHelper::new(uvec2(68, 45));

        let texture_handle = assets.load(FileAssets::ImagesGameTerrainPng.path());
        let texture_atlas = helper.atlas_layout(UVec2::splat(32));
        let texture_atlas_handle = texture_atlases.add(texture_atlas);
        let ui_board = UiBoard::from(&*board);
        let layers_len = ui_board.layers.len() as i32;
        let terrain_spawn: Vec<_> = board
            .get_terrain()
            .keys()
            .iter()
            .flat_map(|pos| {
                ui_board.layers.iter().enumerate().flat_map(|(idx, layer)| {
                    let board_position = BoardPos::from(*pos);
                    if let Some(tile_coords) =
                        auto_tiler.get_tile::<UVec2, Direction>(layer, board_position.into())
                    {
                        Some((
                            ChildOf(*game_world),
                            Sprite::from_atlas_image(
                                texture_handle.clone(),
                                TextureAtlas {
                                    layout: texture_atlas_handle.clone(),
                                    index: helper.index(tile_coords),
                                },
                            ),
                            Transform::from_translation(
                                board_position.get_screen_pos(idx as i32 - layers_len),
                            ),
                        ))
                    } else {
                        None
                    }
                })
            })
            .collect();

        commands.spawn_batch(terrain_spawn);
    }

    fn on_unit_added(
        trigger: On<Insert<UnitComponent>>,
        mut commands: Commands,
        units_query: Query<(&UnitComponent, &BoardPos)>,
        assets: Res<AssetServer>,
        mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    ) {
        let Ok((component, board_pos)) = units_query.get(trigger.entity) else {
            bevy::log::error!("Unit not found on query");
            return;
        };

        let img_path = match component.0.unit_type {
            UnitType::Infantry => FileAssets::ImagesGameUnitsInfantryPng,
            UnitType::Mech => FileAssets::ImagesGameUnitsMechPng,
            UnitType::Reccon => FileAssets::ImagesGameUnitsReconPng,
            UnitType::Tank => FileAssets::ImagesGameUnitsTankPng,
        }
        .path();

        let helper = TileHelper::new(uvec2(5, 8));
        let handler = assets.load(img_path);
        let texture_atlas = helper.atlas_layout(UVec2::splat(32));
        let texture_atlas_handle = texture_atlases.add(texture_atlas);

        let sprite = Sprite::from_atlas_image(
            handler.clone(),
            TextureAtlas {
                layout: texture_atlas_handle.clone(),
                index: 0,
            },
        );
        commands.entity(trigger.entity).insert((
            sprite,
            Transform::from_translation(board_pos.get_screen_pos(1)),
        ));
    }

    fn on_building_added(
        trigger: On<Insert<BuildingComponent>>,
        mut commands: Commands,
        buildings_query: Query<(&BuildingComponent, &BoardPos)>,
        assets: Res<AssetServer>,
        mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    ) {
        let Ok((component, board_pos)) = buildings_query.get(trigger.entity) else {
            bevy::log::error!("Unit not found on query");
            return;
        };
        let helper = TileHelper::new(uvec2(68, 45));

        let texture_handle = assets.load(FileAssets::ImagesGameTerrainPng.path());
        let texture_atlas = helper.atlas_layout(UVec2::splat(32));
        let texture_atlas_handle = texture_atlases.add(texture_atlas);
        let cell = match component.0 {
            BuildingType::City => uvec2(1, 37),
            BuildingType::Airport => uvec2(9, 37),
            BuildingType::Headquarters => uvec2(12, 37),
            BuildingType::ComTower => uvec2(11, 37),
            BuildingType::Factory => uvec2(10, 37),
        };

        commands.entity(trigger.entity).insert((
            Sprite::from_atlas_image(
                texture_handle.clone(),
                TextureAtlas {
                    layout: texture_atlas_handle.clone(),
                    index: helper.index(cell),
                },
            ),
            Transform::from_translation(board_pos.get_screen_pos(0)),
        ));
    }
}

struct UiBoard {
    layers: Vec<BoardLayer>,
    size: (usize, usize),
}

impl From<&Board> for UiBoard {
    fn from(value: &Board) -> Self {
        let layers = {
            let tiles = value.get_terrain();
            [
                BoardLayer::build(
                    &tiles,
                    &HashSet::from([Terrain::Plain, Terrain::Sea, Terrain::Road, Terrain::Beach]),
                    Some(Terrain::Plain),
                ),
                BoardLayer::build(
                    &tiles,
                    &HashSet::from([Terrain::Mountain, Terrain::Forest]),
                    None,
                ),
            ]
            .into()
        };
        Self {
            layers,
            size: value.get_size(),
        }
    }
}

struct BoardLayer {
    tiles: HashMap<UVec2, Terrain>,
}

impl BoardLayer {
    fn build(map: &Matrix<Terrain>, required: &HashSet<Terrain>, fill: Option<Terrain>) -> Self {
        let mut tiles = HashMap::new();
        for (x, y) in map.keys() {
            let coord = uvec2(x as u32, y as u32);
            let tile = map[(x, y)];
            if required.contains(&tile) {
                tiles.insert(coord, tile);
            } else if let Some(default) = fill {
                tiles.insert(coord, default);
            }
        }

        Self { tiles }
    }
}

impl BoardTrait<Terrain, UVec2, Direction> for BoardLayer {
    fn get(&self, pos: &UVec2) -> Option<&Terrain> {
        self.tiles.get(pos)
    }

    fn get_neighbors(
        &self,
        pos: &UVec2,
        directions: &[Direction],
    ) -> Vec<Neighbor<Terrain, Direction>> {
        directions
            .iter()
            .filter_map(|dir| Some((dir, dir.move_point(pos)?)))
            .filter_map(|(dir, neighbor_pos)| {
                self.get(&neighbor_pos)
                    .map(|terrain| Neighbor::new(*terrain, *dir))
            })
            .collect()
    }
}

struct TileHelper {
    size: UVec2,
}

impl TileHelper {
    pub fn new(size: UVec2) -> Self {
        Self { size }
    }

    pub fn index(&self, pos: UVec2) -> usize {
        assert!(self.size.x >= pos.x);
        assert!(self.size.y >= pos.y);
        (pos.y * self.size.x + pos.x) as usize
    }

    pub fn atlas_layout(&self, tile_size: UVec2) -> TextureAtlasLayout {
        TextureAtlasLayout::from_grid(tile_size, self.size.x, self.size.y, None, None)
    }
}
pub fn center_camera(mut camera: Query<&mut Transform, With<Camera>>, board: Res<Board>) {
    let board_size = board.get_size();
    let center = vec3(board_size.0 as f32, board_size.1 as f32, 0.) * (32. / 2.);
    for mut camera in camera.iter_mut() {
        camera.translation = center
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate() {
        assert_eq!(Direction::North.rotate_45(1), Direction::NorthEast);
        assert_eq!(Direction::West.rotate_45(4), Direction::East);
        assert_eq!(Direction::West.rotate_45(8), Direction::West);
        assert_eq!(Direction::West.rotate_45(12), Direction::East);
        assert_eq!(Direction::West.rotate_45(1), Direction::NorthWest);
    }
}
