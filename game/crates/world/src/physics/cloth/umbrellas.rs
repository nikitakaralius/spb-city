//! Зонты столиков: порыв выворачивает купол, потом он встаёт обратно.

use std::f64::consts::PI;

use shared::js;
use shared::math::{Vec3, clamp};
use shared::random::Random;

use super::mesh::ClothMesh;
use super::parts::Umbrella;
use super::{Cloth, ClothFrame, Flap, UmbrellaStand};
use crate::weather::Gust;

const DOME_DROP: [f64; 4] = [0.0, -0.09, -0.23, -0.44];
const INVERTED_RISE: [f64; 4] = [0.0, 0.06, 0.24, 0.52];
const DOME_RADII: [f64; 4] = [0.0, 0.42, 0.84, 1.22];
const INVERTED_RADII: [f64; 4] = [0.0, 0.42, 0.8, 1.06];
const SHAFT_HEIGHT: f64 = 2.09;

impl Umbrella {
    /// Возвращает силу хлопка, если купол сейчас вывернулся или встал обратно.
    fn swing(&mut self, stand: &UmbrellaStand, wind: Gust, wetness: f64, dt: f64, random: &mut dyn Random) -> Option<f64> {
        let is_upright = stand.rotation[4] > 0.7;
        self.flip_cooldown -= dt;
        let mut flap = None;
        if is_upright {
            let strength = wind.gust * wind.speed;
            if self.openness > 0.4 && strength > 5.6 && self.flip_cooldown < 0.0 && random.unit() < dt * (0.35 + wetness * 1.2) {
                self.opening_speed = -9.0;
                self.flip_cooldown = 5.0 + random.unit() * 5.0;
                flap = Some(1.0);
            } else if self.openness < -0.4 && self.flip_cooldown < 0.0 && strength < 4.5 {
                self.opening_speed = 9.0;
                self.flip_cooldown = 6.0;
                flap = Some(0.7);
            }
        }
        let open = self.openness;
        self.opening_speed += (34.0 * (open - open * open * open) - self.opening_speed * 4.5) * dt;
        self.openness = clamp(open + self.opening_speed * dt, -1.35, 1.35);
        let target = if is_upright { [-wind.x * 0.016 * (1.0 + wind.gust), wind.y * 0.016 * (1.0 + wind.gust)] } else { [0.0; 2] };
        self.tilt_speed += ((target[0] - self.tilt[0]) * 60.0 - self.tilt_speed * 5.0) * dt;
        self.tilt[0] += self.tilt_speed * dt;
        self.tilt[1] += (target[1] - self.tilt[1]) * js::min(1.0, dt * 4.0);
        flap
    }

    fn write(&self, mesh: &mut ClothMesh, stand: &UmbrellaStand, wind: Gust, time: f64) {
        let (r, place) = (&stand.rotation, stand.place);
        let [origin_x, origin_z] = mesh.origin;
        let openness = self.openness * 0.5 + 0.5;
        let mut vertex = self.part.first_vertex;
        let mut put = |x: f64, y: f64, z: f64, [nx, ny, nz]: [f64; 3]| {
            let bent_x = x - self.tilt[0] * (y - 1.1);
            let bent_z = z - self.tilt[1] * (y - 1.1);
            let at = [
                r[0] * bent_x + r[1] * y + r[2] * bent_z + place.x - origin_x,
                r[3] * bent_x + r[4] * y + r[5] * bent_z + place.y,
                r[6] * bent_x + r[7] * y + r[8] * bent_z + place.z - origin_z,
            ];
            let normal = [0, 3, 6].map(|row| r[row] * nx + r[row + 1] * ny + r[row + 2] * nz);
            mesh.set(vertex, at, normal);
            vertex += 1;
        };
        let normal_tilt = (INVERTED_RISE[2] + (DOME_DROP[2] - INVERTED_RISE[2]) * openness) / 0.8;
        for sector in 0..8 {
            let sector_angle = (f64::from(sector) * PI) / 4.0;
            put(0.0, SHAFT_HEIGHT, 0.0, [0.0, 1.0, 0.0]);
            for ring in 1..4 {
                let radius = INVERTED_RADII[ring] + (DOME_RADII[ring] - INVERTED_RADII[ring]) * openness;
                let height = SHAFT_HEIGHT + INVERTED_RISE[ring] + (DOME_DROP[ring] - INVERTED_RISE[ring]) * openness;
                for k in 0..3 {
                    let angle = sector_angle + (f64::from(k) * PI) / 8.0;
                    let (cos, sin) = (js::cos(angle), js::sin(angle));
                    let (radius, height) = if k == 1 {
                        let ring = ring as f64;
                        let flutter =
                            js::sin(time * (9.0 + wind.gust * 6.0) + f64::from(sector) * 2.3 + ring) * 0.012 * ring * (0.3 + wind.gust);
                        (radius * 0.955, height + (-0.02 * ring * self.openness + flutter))
                    } else {
                        (radius, height)
                    };
                    put(cos * radius, height, sin * radius, [-cos * normal_tilt, 1.0, -sin * normal_tilt]);
                }
            }
        }
    }
}

impl Cloth {
    /// Раздаёт зонты стоящим столикам. false: ни одного зонта не видно.
    pub(super) fn step_umbrellas(&mut self, frame: &ClothFrame, random: &mut dyn Random, flaps: &mut Vec<Flap>) -> bool {
        let mut is_any_visible = false;
        for stand in frame.stands {
            let index = stand.variant % self.umbrellas.len();
            let umbrella = &mut self.umbrellas[index];
            if (!frame.is_rich && !umbrella.part.is_lite) || umbrella.is_taken {
                continue;
            }
            umbrella.is_taken = true;
            if !umbrella.part.is_shown {
                self.mesh.show(&mut umbrella.part, true);
            }
            let Vec3 { x, z, .. } = stand.place;
            let wind = frame.street.wind(x, -z, frame.time);
            if let Some(strength) = umbrella.swing(stand, wind, frame.wetness, js::min(frame.dt, 0.033), random) {
                flaps.push(Flap { at: stand.place, strength });
            }
            umbrella.write(&mut self.mesh, stand, wind, frame.time);
            is_any_visible = true;
        }
        for umbrella in &mut self.umbrellas {
            if !umbrella.is_taken && umbrella.part.is_shown {
                self.mesh.show(&mut umbrella.part, false);
            }
            umbrella.is_taken = false;
        }
        is_any_visible
    }
}
