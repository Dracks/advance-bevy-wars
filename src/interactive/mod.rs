use std::fmt::Display;

use abw_files::PlayerId;
use bevy::prelude::*;

#[derive(Component, Default, Eq, PartialEq, Debug, Clone, Copy, Deref, DerefMut, Hash)]
pub struct BoardPos(pub UVec2);

impl Display for BoardPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.0.x, self.0.y)
    }
}
impl BoardPos {
    pub fn get_screen_pos(&self, layer: i32) -> Vec3 {
        vec3((self.x * 32) as f32, (self.y * 32) as f32, layer as f32)
    }

    pub fn get_relative_screen_pos(&self, rel: &BoardPos, layer: i32) -> Vec3 {
        let result = self.0.as_vec2() - rel.0.as_vec2();
        vec3(result.x * 32., result.y * 32., layer as f32)
    }
}

impl From<(usize, usize)> for BoardPos {
    fn from(value: (usize, usize)) -> Self {
        Self(uvec2(value.0 as u32, value.1 as u32))
    }
}

impl From<UVec2> for BoardPos {
    fn from(value: UVec2) -> Self {
        Self(value)
    }
}

impl From<IVec2> for BoardPos {
    fn from(value: IVec2) -> Self {
        Self(value.as_uvec2())
    }
}

impl From<BoardPos> for UVec2 {
    fn from(value: BoardPos) -> Self {
        value.0
    }
}

#[derive(Component, Debug, PartialEq, Clone, Copy, Deref)]
pub struct Owner(pub PlayerId);

impl Owner {
    pub fn is_ally(&self, other: &Owner) -> bool {
        self.0 == other.0
    }
}

#[derive(Component, Debug, PartialEq, Clone, Copy)]
pub struct HealthComp(pub u8);

/* impl HealthComp {
    pub fn new() -> Self {
        Self(100)
    }
} */

/* #[derive(Component, Debug)]
pub struct Capturable {
    points: CapturePoints,
    current: Option<Capture>,
}

impl Capturable {
    pub fn new(points: CapturePoints) -> Self {
        Self {
            points,
            current: None,
        }
    }

    pub fn capture(&mut self, player: PlayerId, points: CapturePoints) -> bool {
        let capture = match &mut self.current {
            None => {
                self.current = Some(Capture::new(self.points, player));
                self.current.as_mut().unwrap()
            }
            Some(current) => {
                if current.player != player {
                    *current = Capture::new(self.points, player);
                }
                current
            }
        };

        if capture.pending < points {
            self.current = None;
            true
        } else {
            capture.pending -= points;

            false
        }
    }
}

#[derive(Debug)]
pub struct Capture {
    pending: CapturePoints,
    player: PlayerId,
}

impl Capture {
    fn new(pending: CapturePoints, player: PlayerId) -> Self {
        Self { pending, player }
    }
} */

#[derive(Component, Debug, Clone, Copy)]
// Will be nice to be able to force to have owner
pub struct Income(pub u32);
