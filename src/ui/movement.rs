use std::{
    collections::BTreeMap,
    ops::Bound::{Included, Unbounded},
    u8,
};

use abw_files::{ActionType, MovementDefinition, UnitDefinition};
use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    ui_widgets::Activate,
};
use bevy_flair::style::components::{ClassList, Styled};
use pathfinding::prelude::astar;

use crate::{
    assets::FileAssets,
    game::{
        Board, BuildingComponent, Captured, CurrentPlayer, ExecuteAction, Player, UnitComponent,
    },
    interactive::{BoardPos, HealthComp, Owner},
    ui::{Cursor, HoverCell, InputAction, ShowBoard, direction::Direction, ui_button},
};

const DELAY_FOR_LAYER_TO_SHOW: f32 = 0.05;
const MOVE_OBJECT_SPEED: f32 = 120.0;

pub struct UiMovementPlugin;

impl Plugin for UiMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (on_primary_action, apply_visibility_delayed, move_unit),
        )
        .add_systems(Update, movement_on_hover.run_if(in_state(ShowBoard)))
        .add_observer(on_shown_movement)
        .add_observer(on_remove_show_movement)
        .add_observer(on_unselected_unit)
        .add_observer(on_unit_moved)
        .add_observer(on_unit_restore_movement)
        .add_observer(on_show_actions)
        .add_observer(on_remove_show_actions)
        .add_observer(on_board_pos_changed)
        .add_observer(on_change_current_player);
    }
}

#[derive(Component)]
pub struct Selected;

#[derive(Component)]
pub struct ActionDone;

#[derive(Component, Clone)]
pub struct MovementOption {
    cost: u32,
    can_stay: bool,
    phase: u8,
}

impl From<&PossibleMovement> for MovementOption {
    fn from(value: &PossibleMovement) -> Self {
        Self {
            cost: value.cost,
            can_stay: value.can_stay,
            phase: value.phase,
        }
    }
}

impl Default for MovementOption {
    fn default() -> Self {
        Self {
            cost: 0,
            can_stay: false,
            phase: 0,
        }
    }
}

#[derive(Component, Deref, DerefMut, Clone, Default)]
pub struct Delay(Timer);

#[derive(Component)]
pub struct Movement(Vec<(u8, u32)>, MovementDefinition);

impl From<&UnitDefinition> for Movement {
    fn from(unit: &UnitDefinition) -> Self {
        Movement(
            unit.actions
                .iter()
                .filter_map(|action| {
                    if let ActionType::Movement(ref mov) = action.action {
                        Some((action.phase, mov.points))
                    } else {
                        None
                    }
                })
                .collect(),
            unit.movement.clone(),
        )
    }
}
#[derive(Debug)]
pub struct PossibleMovement {
    pub position: UVec2,
    pub steps: u32,
    pub total_cost: u32,
    pub cost: u32,
    pub can_stay: bool,
    pub phase: u8,
}

impl PossibleMovement {
    fn new(position: UVec2, phase: u8) -> Self {
        Self {
            total_cost: 0,
            steps: 0,
            position,
            cost: 0,
            can_stay: true,
            phase,
        }
    }

    fn next(&self, position: UVec2, cost: u32, phase: u8) -> Self {
        Self {
            total_cost: self.total_cost + cost,
            steps: self.steps + 1,
            position,
            cost,
            can_stay: true,
            phase,
        }
    }
}
impl Movement {
    fn get_movements(
        &self,
        pos: UVec2,
        owner: &Owner,
        board: &Board,
        units_owner: HashMap<UVec2, Owner>,
        phase: u8,
    ) -> Vec<PossibleMovement> {
        let mut movements: HashMap<UVec2, PossibleMovement> = HashMap::default();
        let phase_max_points: BTreeMap<u8, u32> = self
            .0
            .iter()
            .scan(0, |acum, (check_phase, points)| {
                if *check_phase > phase {
                    *acum += points;
                    Some((*check_phase, *acum))
                } else {
                    None
                }
            })
            .collect();
        let Some((current_phase, _)) = phase_max_points.first_key_value() else {
            bevy::log::error!("No possible phases in movement");
            return Vec::new();
        };
        let mut pending_check = vec![PossibleMovement::new(pos, *current_phase)];
        // let total_movement = self.0.iter().filter_map(|mov_with_phase| if mov_with_phase.phase>phase { Some(mov_with_phase.movement.points)} else { None}).sum();

        while let Some(mut to_check) = pending_check.pop() {
            let is_new_or_better = match movements.get(&to_check.position) {
                Some(existing) => existing.total_cost > to_check.total_cost,
                None => true,
            };
            let busy = units_owner.get(&to_check.position);
            let block = match busy {
                None => false,
                Some(other) => {
                    to_check.can_stay = false;
                    !owner.is_ally(other)
                }
            };
            if is_new_or_better && !block {
                for dir in Direction::ADJACENT {
                    let Some(new_pos) = dir.move_point(&to_check.position) else {
                        continue;
                    };
                    let Some(terrain) = board.get(&new_pos) else {
                        continue;
                    };
                    let Some(move_cost) = self.1.cost(terrain) else {
                        continue;
                    };
                    let total_cost = to_check.total_cost + move_cost;
                    let mut phase_cost_from =
                        phase_max_points.range((Included(to_check.phase), Unbounded));
                    if let Some(phase) = phase_cost_from
                        .find(|(_, total)| total_cost <= **total)
                        .map(|(phase, _)| phase)
                    {
                        pending_check.push(to_check.next(new_pos, move_cost, *phase));
                    }
                }
                movements.insert(to_check.position, to_check);
            }
        }
        // bevy::log::info!("We have possible movements! {:?}", movements);
        movements
            .into_iter()
            .map(|(_, movement)| movement)
            .collect()
    }
}

pub fn apply_visibility_delayed(
    mut commands: Commands,
    mut entities: Query<(Entity, &mut Delay)>,
    time: Res<Time>,
) {
    for (entity, mut delay) in entities.iter_mut() {
        delay.tick(time.delta());
        if delay.is_finished() {
            let mut entity = commands.entity(entity);
            entity.remove::<Delay>();
            entity.insert(Visibility::Inherited);
        }
    }
}

pub fn on_unselected_unit(
    trigger: On<Remove<Selected>>,
    mut commands: Commands,
    units_query: Query<&ShowActions>,
) {
    let mut entity_cmd = commands.entity(trigger.entity);
    entity_cmd.remove::<ShowMovement>().remove::<CurrentPath>();
    if let Ok(show_actions) = units_query.get(trigger.entity) {
        if show_actions.0 > 0 {
            entity_cmd.insert(ActionDone {});
        }
        entity_cmd.remove::<ShowActions>();
    }
}

#[derive(Component)]
struct ShowMovement;

fn on_remove_show_movement(
    trigger: On<Remove<ShowMovement>>,
    mut commands: Commands,
    options: Query<(Entity, &ChildOf)>,
    // path_entities: Query<(Entity, &ChildOf), With<PathPosition>>,
) {
    let trigger_entity = trigger.entity;
    for (entity, parent) in options.iter() {
        if trigger_entity == parent.0 {
            commands.entity(entity).despawn();
        }
    }
    /*
    // Todo, investigate why this are already despawned
    for (entity, parent) in path_entities.iter() {
        if trigger_entity == parent.0 {
            commands.entity(entity).despawn();
        }
    } */
}

fn on_shown_movement(
    trigger: On<Insert<ShowMovement>>,
    mut commands: Commands,
    entities_selected: Query<(&Movement, &BoardPos, &Owner), With<Selected>>,
    board: Res<Board>,
    owner_units: Query<(&BoardPos, &Owner), With<UnitComponent>>,
) {
    let entity = trigger.entity;
    let Ok((movement_definition, selected_pos, owner)) = entities_selected.get(entity) else {
        return;
    };
    let owner_units =
        HashMap::from_iter(owner_units.into_iter().map(|(pos, owner)| (pos.0, *owner)));
    let possibilities =
        movement_definition.get_movements(**selected_pos, owner, &board, owner_units, 0);
    for position in possibilities {
        let board_helper = BoardPos::from(position.position);
        let time = Timer::from_seconds(
            position.steps as f32 * DELAY_FOR_LAYER_TO_SHOW,
            TimerMode::Once,
        );
        let option = MovementOption::from(&position);
        let transform = board_helper.get_relative_screen_pos(selected_pos, 0);
        let mut child = commands.spawn_scene(bsn! {
            BoardPos::from(position.position)
            ChildOf(entity)
            option
            Transform::from_translation(
                transform
            )
            Mesh2d(asset_value(Rectangle::new(30., 30.)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::linear_rgba(0., 0., 1., 0.3)))
            Visibility::Hidden
        });
        if position.can_stay {
            child.insert(Delay(time));
        }
        // let child_id = child.id();
        // commands.entity(entity).add_child(child_id);
    }
    // Todo, check the owner, and the player controlling
    commands.entity(entity).insert(CurrentPath::default());
}

#[derive(Component, Default)]
pub struct CurrentPath {
    path: Vec<(BoardPos, u32)>,
}

#[derive(Component, Default, Clone)]
pub struct PathPosition;

#[derive(Debug)]
pub struct PathChanges {
    drop: HashSet<BoardPos>,
    add: Vec<BoardPos>,
}

impl CurrentPath {
    pub fn last(&self) -> Option<&BoardPos> {
        self.path.last().map(|(pos, _)| pos)
    }
    fn total(&self) -> u32 {
        self.path.iter().map(|(_, cost)| cost).sum()
    }

    pub fn contains(&self, position: BoardPos) -> bool {
        self.path.iter().any(|(pos, _)| *pos == position)
    }

    pub fn remove(&mut self, position: BoardPos) -> Option<PathChanges> {
        let Some(index) = self.path.iter().position(|elem| elem.0 == position) else {
            bevy::log::warn!("Trying to remove from the path an invalid value");
            return None;
        };
        let len = self.path.len();
        let index = index + 1;
        if index >= len {
            return None;
        }

        let dropped = self.path.drain(index..len);

        Some(PathChanges {
            drop: dropped.into_iter().map(|(position, _)| position).collect(),
            add: Vec::default(),
        })
    }

    pub fn add_path(
        &mut self,
        source: &BoardPos,
        position: BoardPos,
        total_points: u32,
        paths_costs: &HashMap<UVec2, MovementOption>,
    ) -> Option<PathChanges> {
        let pos: UVec2 = position.into();
        match self.path.last() {
            Some(last_pos) => {
                let new_path = paths_costs.movement_path(&last_pos.0.into(), &pos)?;
                if new_path.1 + self.total() > total_points {
                    let Some(full_path) = paths_costs.movement_path(&(*source).into(), &pos) else {
                        bevy::log::error!(
                            "Not found path from source ({:?}) to dest ({})",
                            source,
                            pos
                        );
                        return None;
                    };
                    if new_path.1 > total_points {
                        bevy::log::error!(
                            "Full path ({} -> {}:{}) is bigger than movement points ({}) ",
                            source.0,
                            position.0,
                            new_path.1,
                            total_points
                        );
                        return None;
                    }
                    // println!("Full path {:#?}", full_path);
                    let path_pairs: Vec<(BoardPos, u32)> = full_path
                        .0
                        .iter()
                        .map(|new_pos| {
                            (
                                (*new_pos).into(),
                                paths_costs
                                    .get(new_pos)
                                    .expect("The cost should be there")
                                    .cost,
                            )
                        })
                        .collect();
                    let drop: Vec<_> = self.path.iter().map(|(pos, _)| *pos).collect();
                    let new: Vec<_> = path_pairs.iter().map(|(pos, _)| *pos).collect();
                    let common: HashSet<_> = drop
                        .iter()
                        .filter(|elem| new.contains(elem))
                        .cloned()
                        .collect();
                    self.path = path_pairs;
                    Some(PathChanges {
                        drop: drop
                            .into_iter()
                            .filter(|test| !common.contains(test))
                            .collect(),
                        add: new
                            .into_iter()
                            .filter(|test| !common.contains(test))
                            .collect(),
                    })
                } else {
                    let to_extend: Vec<_> = new_path
                        .0
                        .iter()
                        .skip(1)
                        .map(|new_pos| {
                            (
                                (*new_pos).into(),
                                paths_costs
                                    .get(new_pos)
                                    .expect("The cost should be there")
                                    .cost,
                            )
                        })
                        .collect();
                    // println!("To extend {:#?}", to_extend);
                    self.path.extend(to_extend.iter());

                    Some(PathChanges {
                        drop: Default::default(),
                        add: to_extend.iter().map(|(pos, _)| *pos).collect(),
                    })
                }
            }
            None => {
                let option = paths_costs.get(&pos)?;
                self.path.push((position, option.cost));
                Some(PathChanges {
                    drop: Default::default(),
                    add: vec![position],
                })
            }
        }
    }
}

trait SearchPath<T> {
    fn movement_path(&self, origin: &T, dest: &T) -> Option<(Vec<T>, u32)>;
}

impl SearchPath<UVec2> for HashMap<UVec2, MovementOption> {
    fn movement_path(&self, origin: &UVec2, dest: &UVec2) -> Option<(Vec<UVec2>, u32)> {
        astar(
            origin,
            |test| {
                let mut new: Vec<(UVec2, u32)> = Vec::new();
                for dir in Direction::ADJACENT {
                    let Some(new_pos) = dir.move_point(test) else {
                        continue;
                    };
                    let Some(option) = self.get(&new_pos) else {
                        continue;
                    };
                    new.push((new_pos, option.cost))
                }
                new
            },
            |test| test.manhattan_distance(*dest),
            |test| test == dest,
        )
    }
}

pub fn movement_on_hover(
    mut commands: Commands,
    mut hover_reader: MessageReader<HoverCell>,
    mut selected: Query<
        (Entity, &mut CurrentPath, &Movement, &BoardPos, &Owner),
        (With<Selected>, Without<ActionDone>),
    >,
    possible_paths: Query<(&MovementOption, &BoardPos)>,
    current_path: Query<(Entity, &BoardPos), With<PathPosition>>,
    current_player: Single<&Player, With<CurrentPlayer>>,
) {
    let Ok((unit, ref mut show_path, movement, selected_pos, owner)) = selected.single_mut() else {
        return;
    };
    if owner.0 != current_player.id {
        return;
    }
    let cell_costs: HashMap<UVec2, MovementOption> = possible_paths
        .iter()
        .map(|(path, pos)| ((*pos).into(), path.clone()))
        .collect();
    for hover in hover_reader.read() {
        let Some(hovered_option) = cell_costs.get(&hover.cell) else {
            continue;
        };
        if !hovered_option.can_stay {
            continue;
        }
        let position = BoardPos::from(hover.cell);

        let changes = if show_path.contains(position) {
            show_path.remove(position)
        } else {
            show_path.add_path(
                selected_pos,
                position,
                movement.0.iter().fold(0, |accum, item| accum + item.1),
                &cell_costs,
            )
        };
        if let Some(changes) = changes {
            if !changes.drop.is_empty() {
                let entities_to_drop = current_path.iter().filter_map(|(entity, position)| {
                    if changes.drop.contains(position) {
                        Some(entity)
                    } else {
                        None
                    }
                });
                for to_drop in entities_to_drop {
                    commands.entity(to_drop).despawn();
                }
            }
            for to_add in changes.add {
                let transform = to_add.get_relative_screen_pos(selected_pos, 0);
                commands.spawn_scene(bsn! {
                    Transform::from_translation(
                        transform
                    )
                    BoardPos::from(to_add)
                    ChildOf(unit)
                    PathPosition
                    Mesh2d(asset_value(Rectangle::new(30., 30.)))
                    MeshMaterial2d<ColorMaterial>(asset_value(Color::linear_rgba(0., 1., 0., 0.3)))
                });
            }
        }
    }
}

#[derive(Component)]
pub struct ShowActions(u8);

pub fn on_primary_action(
    mut commands: Commands,
    mut input_reader: MessageReader<InputAction>,
    units: Query<(Entity, &BoardPos), With<UnitComponent>>,
    current_selected: Query<(Entity, Option<&CurrentPath>, &BoardPos), With<Selected>>,
    possible_movements: Query<(&MovementOption, &BoardPos)>,
    cursor: Single<&Cursor>,
) {
    for input in input_reader.read() {
        if *input != InputAction::PrimaryAction {
            continue;
        }
        let pos = cursor.position;
        let current_selected = current_selected.single().ok();
        if let Some(current_selected) = current_selected {
            if let Some(path) = current_selected.1
                && let Some(last_pos) = path.last()
                && last_pos == &pos.into()
            {
                let Some((movement_option, _)) =
                    possible_movements.iter().find(|(_, pos)| *pos == last_pos)
                else {
                    bevy::log::error!("Possible movement not found for {:?}", last_pos);
                    return;
                };
                commands
                    .entity(current_selected.0)
                    .insert(MoveObject::from(path))
                    .insert(BoardPos::from(pos))
                    .remove::<ShowMovement>()
                    .insert(ShowActions(movement_option.phase));
                bevy::log::info!("Setting orders!");
                return;
            }
            if **current_selected.2 == pos {
                commands
                    .entity(current_selected.0)
                    .remove::<ShowMovement>()
                    .insert(ShowActions(0));
                /* commands
                .entity(current_selected.0)
                .remove::<Selected>()
                .insert(ActionDone)
                .insert(MoveObject::from(path))
                .insert(BoardPos::from(pos)); */
                bevy::log::info!("Setting orders!");
                return;
            }
        }

        let Some(unit) = units.iter().find_map(|(entity, unit_pos)| {
            if **unit_pos == pos {
                Some(entity)
            } else {
                None
            }
        }) else {
            if let Some(current_selected) = current_selected {
                commands.entity(current_selected.0).remove::<Selected>();
            }
            return;
        };
        if let Some(current_selected) = current_selected {
            commands.entity(current_selected.0).remove::<Selected>();
        }
        commands.entity(unit).insert(Selected).insert(ShowMovement);
    }
}

#[derive(Component)]
pub struct MoveObject(Vec<BoardPos>);

impl From<&CurrentPath> for MoveObject {
    fn from(value: &CurrentPath) -> Self {
        Self(
            value
                .path
                .iter()
                .map(|(pos, _)| pos)
                .cloned()
                .rev()
                .collect(),
        )
    }
}

impl MoveObject {}

pub fn move_unit(
    mut commands: Commands,
    mut to_move: Query<(Entity, &mut Transform, &mut MoveObject)>,
    time: Res<Time>,
) {
    let step = time.delta_secs() * MOVE_OBJECT_SPEED;
    for (entity, ref mut transform, ref mut movement) in to_move.iter_mut() {
        let mut current = transform.translation;
        let mut pending = step;
        let mut next_opt = movement.0.pop();
        while let Some(next) = next_opt
            && pending > 0.
        {
            let pos = next.get_screen_pos(0).with_z(current.z);
            let distance = current.distance(pos);
            if pending > distance {
                next_opt = movement.0.pop();
                pending -= distance;
                current = pos;
            } else {
                let diff = (pos - current).normalize();
                movement.0.push(next);
                current += diff * pending;
                pending = 0.;
            }
        }
        if movement.0.is_empty() {
            commands.entity(entity).remove::<MoveObject>();
        }

        transform.translation = current;
    }
}

fn on_unit_moved(
    trigger: On<Insert<ActionDone>>,
    mut query_done: Query<&mut Sprite, With<ActionDone>>,
) {
    let Ok(ref mut sprite) = query_done.get_mut(trigger.entity) else {
        bevy::log::warn!("Entity not found to grey out");
        return;
    };

    sprite.color = Color::srgba(0.5, 0.5, 0.5, 0.8);
}

fn on_unit_restore_movement(
    trigger: On<Remove<ActionDone>>,
    mut query_units: Query<&mut Sprite, With<UnitComponent>>,
) {
    let Ok(ref mut sprite) = query_units.get_mut(trigger.entity) else {
        bevy::log::warn!("Entity not found to restore");
        return;
    };

    sprite.color = Color::srgba(1., 1., 1., 1.);
}

fn on_change_current_player(
    trigger: On<Remove<CurrentPlayer>>,
    mut commands: Commands,
    players: Query<&Player>,
    units: Query<(Entity, &Owner), With<ActionDone>>,
) {
    let Ok(player) = players.get(trigger.entity) else {
        bevy::log::error!("Player info not found");
        return;
    };

    for (entity, owner) in units.iter() {
        if owner.0 == player.id {
            commands.entity(entity).remove::<ActionDone>();
        }
    }
}

#[derive(Component, Clone, Default)]
pub struct ActionsMenu;

fn on_show_actions(
    _: On<Insert<ShowActions>>,
    mut commands: Commands,
    camera: Query<(&Camera, &GlobalTransform)>,
    selected_query: Query<(
        Entity,
        &BoardPos,
        &GlobalTransform,
        Option<&UnitComponent>,
        &Owner,
        &ShowActions,
    )>,
    buildings_query: Query<(Entity, &BuildingComponent, &BoardPos, &Owner)>,
    current_player: Single<&Player, With<CurrentPlayer>>,
) {
    let Ok(camera) = camera.single() else {
        bevy::log::error!("More than one camera found!");
        return;
    };

    let Ok((_, board_pos, global_pos, unit_comp, selected_owner, show_action)) =
        selected_query.single()
    else {
        bevy::log::warn!("No entity found for show actions");
        return;
    };

    if selected_owner.0 != current_player.id {
        return;
    }

    let Ok(in_screen_pos) = camera
        .0
        .world_to_viewport(camera.1, global_pos.translation())
    else {
        bevy::log::error!("Cannot transform the selected object pos to the UI");
        return;
    };

    let menu = commands
        .spawn_scene(bsn! {
            Styled::StyleSheet({FileAssets::MenuStyleUiCss.path()})
            ActionsMenu
            Name::new("select-menu")
                Node {
                    left: px(in_screen_pos.x),
                    top: px(in_screen_pos.y),
                }
                ClassList::new("vertical_panel panel")
        })
        .id();

    if let Some(unit_info) = unit_comp {
        for action in unit_info
            .0
            .actions
            .iter()
            .filter(|action| action.phase > show_action.0)
        {
            match action.action {
                ActionType::Movement(_) => {
                    commands.spawn_scene(bsn! {
                        ChildOf(menu)
                        @ui_button("Move")
                    });
                }
                ActionType::Attack => {
                    commands.spawn_scene(bsn! {
                        ChildOf(menu)
                        @ui_button("Attack")
                    });
                }
                ActionType::Capture => {
                    if let Some(building_info) =
                        buildings_query.iter().find(|pack| pack.2 == board_pos)
                        && building_info.3 != selected_owner
                    {
                        commands.spawn_scene(bsn! {
                            ChildOf(menu)
                            @ui_button("Capture")
                            on(on_capture_building)
                        });
                    }
                }
            }
        }

        commands.spawn_scene(bsn!{
            @ui_button("Wait")
            ChildOf(menu)
            on(|_: On<Activate>, mut commands: Commands, unit_query: Query<Entity, With<Selected>> | {
                let Ok(entity) = unit_query.single() else {
                    bevy::log::error!("Not found selected");
                    return;
                };
                let mut entity_cmds = commands
                    .entity(entity);
                entity_cmds
                    .remove::<Selected>()
                    .insert(ActionDone);
            })
        });
    }
}

fn on_capture_building(
    _: On<Activate>,
    mut commands: Commands,
    selected_query: Query<(Entity, &UnitComponent, &BoardPos, &HealthComp, &Owner), With<Selected>>,
    buildings_query: Query<(Entity, &BoardPos, Option<&Captured>)>,
    mut actions_wrt: MessageWriter<ExecuteAction>,
) {
    let Ok((entity, component, unit_pos, health, owner)) = selected_query.single() else {
        bevy::log::error!("Selected query not found on capture building");
        return;
    };

    let Some(building) = buildings_query.iter().find(|(_, pos, _)| *pos == unit_pos) else {
        bevy::log::error!("Not found building to capture on {}", unit_pos);
        return;
    };

    bevy::log::info!("OnCapture: {} * {} /100", health.0, component.0.capture);
    let points_capture = ((health.0 as u32) * (component.0.capture as u32) / 100) as u8;

    actions_wrt.write(ExecuteAction::Capture(unit_pos.0));

    // Todo: move the 20 into some variable
    let capture = building.2.map_or(20, |captured| **captured);
    bevy::log::info!("Points to capt: {points_capture} vs {capture}");
    if capture <= points_capture {
        commands
            .entity(building.0)
            .remove::<Captured>()
            .insert(owner.clone());
    } else {
        let pending = capture - points_capture;
        bevy::log::info!("Pending: {}", pending);
        commands.entity(building.0).insert(Captured(pending));
    }
    commands
        .entity(entity)
        .remove::<ShowActions>()
        .remove::<Selected>()
        .insert(ActionDone {});
}

fn on_remove_show_actions(
    _: On<Remove<ShowActions>>,
    mut commands: Commands,
    actions_menu: Query<Entity, With<ActionsMenu>>,
) {
    for entity in actions_menu.iter() {
        commands.entity(entity).despawn();
    }
}

fn on_board_pos_changed(
    trigger: On<Discard<BoardPos>>,
    units_query: Query<&BoardPos, With<UnitComponent>>,
    buildings_query: Query<(Entity, &BoardPos), With<BuildingComponent>>,
    mut commands: Commands,
) {
    let Ok(unit_info) = units_query.get(trigger.entity) else {
        return;
    };

    let Some((building, _)) = buildings_query.iter().find(|(_, pos)| *pos == unit_info) else {
        return;
    };

    commands.entity(building).remove::<Captured>();
}
#[cfg(test)]
mod tests {
    use super::*;

    fn get_basic_costs() -> HashMap<UVec2, MovementOption> {
        HashMap::from_iter(
            vec![
                (uvec2(1, 1), 0),
                (uvec2(1, 2), 17),
                (uvec2(1, 3), 10),
                (uvec2(1, 4), 10),
                (uvec2(2, 1), 10),
                (uvec2(2, 2), 7),
                (uvec2(2, 3), 7),
                (uvec2(3, 1), 10),
            ]
            .into_iter()
            .map(|(pos, cost)| {
                (
                    pos,
                    MovementOption {
                        cost,
                        can_stay: true,
                        phase: 1,
                    },
                )
            }),
        )
    }

    #[test]
    fn test_basic_extend_path() {
        let mut subject = CurrentPath {
            path: vec![(UVec2::new(1, 1).into(), 0)],
        };
        let changes = subject.add_path(
            &uvec2(1, 1).into(),
            uvec2(3, 1).into(),
            50,
            &get_basic_costs(),
        );

        assert!(changes.is_some());
        let changes = changes.unwrap();
        assert_eq!(changes.drop.len(), 0);
        println!("changes: {:#?}", changes.add);
        assert_eq!(changes.add.len(), 2);
    }

    #[test]
    fn test_full_path() {
        let mut subject = CurrentPath {
            path: vec![(UVec2::new(1, 1).into(), 0), (uvec2(1, 2).into(), 17)],
        };
        let changes = subject.add_path(
            &uvec2(1, 1).into(),
            uvec2(2, 3).into(),
            30,
            &get_basic_costs(),
        );

        assert!(changes.is_some());
        let changes = changes.unwrap();
        assert_eq!(changes.drop.len(), 1);
        println!("changes: {:#?}", changes.add);
        assert_eq!(changes.add.len(), 3);
    }
}
