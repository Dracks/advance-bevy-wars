use bevy::{
    prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef,
    sprite_render::SpriteMaterialPlugin,
};

use crate::{assets::FileAssets, interactive::Owner};

pub struct ObjectColorsPlugin;

impl Plugin for ObjectColorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SpriteMaterialPlugin::<ObjectColorExtension>::default())
            .add_observer(on_owner_set_material)
            .insert_resource(PlayerColors::default());
    }
}

#[derive(AsBindGroup, Asset, Reflect, Clone)]
pub struct ObjectColorExtension {
    #[uniform(100)]
    color: LinearRgba,
}

impl MaterialExtension2d for ObjectColorExtension {
    fn fragment_shader() -> Option<ShaderRef> {
        Some(FileAssets::ShadersObjectColorWesl.path().into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerColor {
    White,
    Red,
    Blue,
    Teal,
    Purple,
    Yellow,
    Orange,
    Green,
    LightPink,
    Violet,
    LightGrey,
    DarkGreen,
    Brown,
    LightGreen,
    DarkGrey,
    Pink,
}

impl From<PlayerColor> for Color {
    fn from(value: PlayerColor) -> Self {
        match value {
            PlayerColor::White => Color::srgb(0.996, 0.996, 0.996),
            PlayerColor::Red => Color::srgb(0.703, 0.078, 0.117),
            PlayerColor::Blue => Color::srgb(0.0, 0.258, 0.996),
            PlayerColor::Teal => Color::srgb(0.109, 0.652, 0.914),
            PlayerColor::Purple => Color::srgb(0.199, 0.102, 0.781),
            PlayerColor::Yellow => Color::srgb(0.918, 0.879, 0.160),
            PlayerColor::Orange => Color::srgb(0.992, 0.539, 0.055),
            PlayerColor::Green => Color::srgb(0.086, 0.5, 0.0),
            PlayerColor::LightPink => Color::srgb(0.812, 0.648, 0.984),
            PlayerColor::Violet => Color::srgb(0.121, 0.004, 0.785),
            PlayerColor::LightGrey => Color::srgb(0.320, 0.328, 0.320),
            PlayerColor::DarkGreen => Color::srgb(0.062, 0.383, 0.273),
            PlayerColor::Brown => Color::srgb(0.305, 0.281, 0.016),
            PlayerColor::LightGreen => Color::srgb(0.586, 0.996, 0.566),
            PlayerColor::DarkGrey => Color::srgb(0.137, 0.137, 0.137),
            PlayerColor::Pink => Color::srgb(0.895, 0.355, 0.688),
        }
    }
}

#[derive(Resource, Debug)]
pub struct PlayerColors {
    neutral: Color,
    players: Vec<Color>,
}

impl PlayerColors {
    pub fn get(&self, player: u8) -> &Color {
        if player == 0 {
            &self.neutral
        } else {
            let player = player as usize;
            if player > self.players.len() {
                bevy::log::error!("player Id is bigger than players.len");
            }

            let idx = (player - 1) % self.players.len();
            self.players.get(idx).expect("I already did the mod!")
        }
    }
    pub fn material(&self, owner: u8) -> ObjectColorExtension {
        bevy::log::info!("Material for {owner} {:?}", self.neutral);
        ObjectColorExtension {
            color: self.get(owner).to_linear(),
        }
    }
}

impl Default for PlayerColors {
    fn default() -> Self {
        Self {
            neutral: PlayerColor::LightGrey.into(),
            players: [
                PlayerColor::Red,
                PlayerColor::Blue,
                PlayerColor::Green,
                PlayerColor::Orange,
            ]
            .iter()
            .map(|color| (*color).into())
            .collect(),
        }
    }
}

fn on_owner_set_material(
    trigger: On<Insert<Owner>>,
    mut commands: Commands,
    owned_objects: Query<&Owner>,
    player_colors: Res<PlayerColors>,
    mut sprite_material: ResMut<Assets<ObjectColorExtension>>,
) {
    let Ok(owner) = owned_objects.get(trigger.entity) else {
        bevy::log::warn!("Inserted owner not found");
        return;
    };

    let material = SpriteMaterial(sprite_material.add(player_colors.material(owner.0)));
    commands.entity(trigger.entity).insert(material);
}
