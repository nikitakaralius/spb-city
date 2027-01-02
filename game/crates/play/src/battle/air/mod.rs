//! Самолёт, парапланы и ветер: то, что видно и слышно в небе. В городе то же самое, только без самолёта.

pub mod canopy_model;
pub mod gliders;
mod layers;
pub mod loudness;
pub mod plane_model;
pub mod shape;

use shared::js::sin;
use shared::motion::PlayerMode;
use sound::engines::Mix;

use super::round::PlanePlace;
use crate::net::pilot::{Glider, PlayerView};
use gliders::{Flyer, Gliders, Wing};
pub use layers::{AirLayers, canopy_defines};
pub(crate) use layers::{blade_defines, square};
use loudness::{Listener, hear_plane, hear_wind};

/// Самолёт с креном и тангажом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwayingPlane {
    pub place: PlanePlace,
    pub bank: f64,
    pub pitch: f64,
}

/// Параплан, о котором ещё ничего не известно.
const HANGING: Glider = Glider { is_open: true, canopy: 1.0, bank: 0.0, sink: 0.0, speed: 0.0 };

/// Лёгкая болтанка: самолёт не едет по рельсам.
pub fn sway(plane: PlanePlace, now: f64) -> SwayingPlane {
    let time = now / 1000.0;
    SwayingPlane {
        place: PlanePlace { height: plane.height + sin(time * 0.9) * 0.35 + sin(time * 0.37) * 0.5, ..plane },
        bank: sin(time * 0.53) * 0.035 + sin(time * 1.31) * 0.012,
        pitch: sin(time * 0.71) * 0.014,
    }
}

/// Что слышно в небе.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirSound {
    pub motor: Option<Mix>,
    pub wind: Option<Mix>,
}

#[derive(Clone, Debug, Default)]
pub struct Air {
    gliders: Gliders,
    wings: Vec<Wing>,
}

impl Air {
    /// `flyers`: сам игрок и все, кто рядом.
    pub fn step(&mut self, player: &PlayerView, plane: Option<&PlanePlace>, flyers: &[Flyer], dt: f64) -> AirSound {
        self.wings = self.gliders.step(flyers, dt);
        let &PlayerView { x, y, eye_height: height, yaw, .. } = player;
        let wind = (player.mode == PlayerMode::Glide).then(|| hear_wind(player.glider.as_ref().unwrap_or(&HANGING)));
        AirSound { motor: plane.map(|plane| hear_plane(plane, &Listener { x, y, height, yaw })), wind }
    }

    /// Парапланы в этом кадре. Свой висит ровно над тем местом, куда игрок уже сдвинулся.
    pub fn wings(&self, pilot: &Flyer) -> Vec<Wing> {
        let mut wings = self.wings.clone();
        for wing in wings.iter_mut().filter(|wing| wing.id == pilot.id && wing.is_flying) {
            wing.hang_over(pilot);
        }
        wings
    }
}
