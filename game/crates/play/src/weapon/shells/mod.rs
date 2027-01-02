//! Гильзы: вылетают из окна, скачут по земле, лежат и пропадают.

mod case;

use std::f64::consts::PI;

use shared::js;
use shared::math::Vec3;
use shared::random::Random;

use super::catalog::v;
use super::names::WeaponName;
use crate::shots::Terrain;

pub use case::{Case, build_case};

pub const LIMIT: usize = 120;
const KEEP: f64 = 45.0;
const SHRINK: f64 = 1.0;
const GRAVITY: f64 = 9.8;
const QUIET: f64 = 0.5;

struct Kind {
    radius: f64,
    length: f64,
    is_plastic: bool,
}

const fn kind(name: WeaponName) -> Kind {
    let (radius, length) = match name {
        WeaponName::Pistol => (0.0055, 0.021),
        WeaponName::Rifle => (0.0055, 0.045),
        WeaponName::Shotgun | WeaponName::Aa12 | WeaponName::Saiga => (0.0105, 0.066),
        WeaponName::Beretta => (0.0058, 0.023),
        WeaponName::Mp9 | WeaponName::Apc9 | WeaponName::Vityaz | WeaponName::Pp2000 => (0.005, 0.019),
        WeaponName::Scar => (0.006, 0.051),
        WeaponName::Mrad => (0.0074, 0.07),
        WeaponName::Barrett => (0.0102, 0.099),
        WeaponName::Ak12 => (0.005, 0.039),
        WeaponName::Akm => (0.0057, 0.0387),
        WeaponName::Svch => (0.0062, 0.054),
    };
    Kind { radius, length, is_plastic: matches!(name, WeaponName::Shotgun | WeaponName::Aa12 | WeaponName::Saiga) }
}

/// Гильза в полёте или на земле. Место в осях сцены.
#[derive(Clone, Debug)]
struct Shell {
    name: WeaponName,
    at: Vec3,
    speed: Vec3,
    yaw: f64,
    turn: f64,
    /// Кувыркание и его скорость.
    tumble: f64,
    spin: f64,
    age: f64,
    bounces: u32,
    is_still: bool,
}

/// Место, размер и цвет одной гильзы для шейдера.
pub type ShellInstance = [[f64; 4]; 2];

impl Shell {
    fn instance(&self) -> ShellInstance {
        let Kind { radius, length, is_plastic } = kind(self.name);
        let size = js::clamp((KEEP + SHRINK - self.age) / SHRINK, 0.0, 1.0);
        [[self.at.x, self.at.y, self.at.z, self.yaw], [self.tumble, radius * size, length * size, f64::from(u8::from(is_plastic))]]
    }

    fn bounce(&mut self, impact: f64, random: &mut dyn Random) {
        let x = self.speed.x * 0.55 + (random.unit() - 0.5) * 0.5;
        let y = impact * (0.28 + random.unit() * 0.16);
        let z = self.speed.z * 0.55 + (random.unit() - 0.5) * 0.5;
        self.speed = v(x, y, z);
        self.spin *= -0.6;
        self.turn = (random.unit() - 0.5) * 14.0;
    }
}

/// Гильза упала: чья она и насколько громко.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    pub name: WeaponName,
    pub loudness: f64,
}

/// Кто слышит, как гильза упала. Звучит прямо сейчас, в том же городе.
pub type OnLand<'a, City> = &'a mut dyn FnMut(&mut City, Landed, &mut dyn Random);

#[derive(Clone, Debug, Default)]
pub struct Shells(Vec<Shell>);

impl Shells {
    pub fn add(&mut self, name: WeaponName, at: Vec3, speed: Vec3, yaw: f64, random: &mut dyn Random) {
        let spin = random.side() * (14.0 + random.unit() * 16.0);
        let turn = (random.unit() - 0.5) * 16.0;
        self.0.push(Shell { name, at, speed, yaw: -yaw, turn, tumble: 0.0, spin, age: 0.0, bounces: 0, is_still: false });
        if self.0.len() > LIMIT {
            self.0.remove(0);
        }
    }

    /// `listener`: где стоит игрок в осях города.
    pub fn step<City: Terrain + ?Sized>(
        &mut self,
        dt: f64,
        city: &mut City,
        listener: [f64; 2],
        random: &mut dyn Random,
        on_land: OnLand<City>,
    ) {
        for i in (0..self.0.len()).rev() {
            let shell = &mut self.0[i];
            shell.age += dt;
            if !shell.is_still {
                shell.speed.y -= GRAVITY * dt;
                shell.at += shell.speed * dt;
                shell.tumble += shell.spin * dt;
                shell.yaw += shell.turn * dt;
                let Vec3 { x, y, z } = shell.at;
                let floor = city.ground(x, -z, Some(y + 1.0)).unwrap_or_else(|| city.water_level()) + kind(shell.name).radius;
                if y <= floor && shell.speed.y < 0.0 {
                    land(shell, floor, city, listener, random, on_land);
                }
            }
            if shell.age > KEEP + SHRINK {
                self.0.remove(i);
            }
        }
    }

    pub fn instances(&self) -> Vec<ShellInstance> {
        self.0.iter().map(Shell::instance).collect()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

fn land<City: Terrain + ?Sized>(
    shell: &mut Shell,
    floor: f64,
    city: &mut City,
    listener: [f64; 2],
    random: &mut dyn Random,
    on_land: OnLand<City>,
) {
    let (x, z) = (shell.at.x, shell.at.z);
    let impact = -shell.speed.y;
    shell.at.y = floor;
    if city.has_water(x, -z) && floor < 0.0 {
        shell.age = f64::INFINITY;
        return;
    }
    if shell.bounces == 0 {
        let loudness = (0.75 + random.unit() * 0.35) / (1.0 + js::hypot(&[x - listener[0], -z - listener[1]]) / 6.0);
        on_land(city, Landed { name: shell.name, loudness }, random);
    }
    shell.bounces += 1;
    if impact < QUIET {
        shell.is_still = true;
        shell.tumble = js::round(shell.tumble / PI) * PI;
    } else {
        shell.bounce(impact, random);
    }
}
