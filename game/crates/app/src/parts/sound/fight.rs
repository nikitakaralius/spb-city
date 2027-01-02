//! Стрельба, крики и погоня на слух.

use crate::parts::weapon::Noise;
use crate::world::World;
use play::shots::Thud;
use play::weapon::names;
use sound::city::Hit;
use sound::gun::{GunPlay, GunStep};

fn step_of(step: names::GunStep) -> GunStep {
    match step {
        names::GunStep::Shot => GunStep::Shot,
        names::GunStep::Quiet => GunStep::Quiet,
        names::GunStep::MagazineOut => GunStep::MagazineOut,
        names::GunStep::MagazineIn => GunStep::MagazineIn,
        names::GunStep::Bolt => GunStep::Bolt,
        names::GunStep::Pump => GunStep::Pump,
        names::GunStep::Shell => GunStep::Shell,
        names::GunStep::Dry => GunStep::Dry,
        names::GunStep::Raise => GunStep::Raise,
        names::GunStep::Casing => GunStep::Casing,
        names::GunStep::Pickup => GunStep::Pickup,
    }
}

pub fn hear(world: &mut World) {
    let World { sound, weapon, people, police, .. } = world;
    for noise in weapon.noises.drain(..) {
        match noise {
            Noise::Gun(heard) => {
                let play = GunPlay { loudness: heard.loudness, pan: heard.pan, tone: heard.tone.unwrap_or(0.), delay: heard.delay };
                sound.play_gun(step_of(heard.step), heard.weapon.map(names::WeaponName::key), play);
            }
            Noise::Whizz { closeness, pan } => sound.city.whizz(closeness, pan),
            Noise::Thud { thud, loudness } => {
                let hit = match thud {
                    Thud::Melon => Hit::Melon,
                    Thud::Box => Hit::Box,
                    Thud::Splash => Hit::Splash,
                    Thud::Metal => Hit::Metal,
                };
                sound.city.hit(hit, loudness, 0.);
            }
        }
    }
    for voice in people.cries.drain(..) {
        sound.city.ouch(voice);
    }
    if std::mem::take(&mut weapon.is_kill_new) {
        sound.play_gun(GunStep::Kill, None, GunPlay::default());
    }
    if let Some(siren) = police.siren.take() {
        sound.city.siren(siren.distance, siren.side);
    }
    sound.mood.is_wanted = police.level() > 0;
}
