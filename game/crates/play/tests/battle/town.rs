use play::battle::BattleTown;
use play::jet::JetTown;
use play::shots::{Aftermath, BodyId, LooseThing, PersonId, Push, ShotMap, SolidCar, Spill, Target, Terrain, Thud};
use play::weapon::city::{City, Heard};
use play::weapon::crates::Streets;
use render::particles::Puff;
use shared::math::Vec3;
use shared::random::Random;

/// Что город услышал и увидел, в том порядке, в каком всё случилось.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Text(String),
    Values(Vec<f64>),
}

/// Ровная земля без машин. Крыши по желанию.
pub struct Town {
    pub roof: fn(f64, f64) -> f64,
    pub notes: Vec<Note>,
}

impl Default for Town {
    fn default() -> Self {
        Self { roof: |_, _| -1.0, notes: Vec::new() }
    }
}

impl Town {
    pub fn note(&mut self, kind: &str, values: &[f64]) {
        self.notes.extend([Note::Text(kind.to_owned()), Note::Values(values.to_vec())]);
    }
}

impl Terrain for Town {
    fn ground(&self, _: f64, _: f64, _: Option<f64>) -> Option<f64> {
        Some(0.0)
    }

    fn has_water(&self, _: f64, _: f64) -> bool {
        false
    }

    fn water_level(&self) -> f64 {
        -1.5
    }
}

impl BattleTown for Town {
    fn is_inside_building(&self, _: f64, _: f64) -> bool {
        false
    }

    fn roof(&self, x: f64, y: f64) -> f64 {
        (self.roof)(x, y)
    }
}

impl ShotMap for Town {
    fn roof(&self, x: f64, y: f64) -> f64 {
        (self.roof)(x, y)
    }

    fn is_solid(&self, _: f64, _: f64) -> bool {
        false
    }

    fn push_off_cars(&self, x: f64, y: f64) -> [f64; 2] {
        [x, y]
    }

    fn cars(&self) -> Vec<SolidCar> {
        Vec::new()
    }

    fn things(&self) -> Vec<LooseThing> {
        Vec::new()
    }

    fn find_person(&self, _: Vec3, _: Vec3, _: f64) -> Option<(Target, f64)> {
        None
    }
}

impl Aftermath for Town {
    fn emit(&mut self, puff: &Puff) {
        let Puff { count, place, velocity, spread, size, life, gravity, color: [r, g, b], alpha } = *puff;
        let ([x, y, z], [vx, vy, vz]) = (place.to_array(), velocity.to_array());
        self.note("emit", &[count as f64, x, y, z, vx, vy, vz, spread, size, life, gravity, r, g, b, alpha]);
    }

    fn splash(&mut self, _: Vec3, _: f64) {}

    fn sound(&mut self, _: Thud, _: f64) {}

    fn push(&mut self, _: BodyId, _: Push) {}

    fn stain(&mut self, _: Spill, _: &mut dyn Random) {}

    fn hit_person(&mut self, _: &Target, _: Vec3, _: f64, _: &mut dyn Random) {}

    fn is_down(&self, _: PersonId) -> bool {
        false
    }

    fn is_tough(&self, _: PersonId) -> bool {
        false
    }

    fn endure(&mut self, _: PersonId, _: f64) -> bool {
        false
    }

    fn panic(&mut self, at: Vec3) {
        self.note("panic", &at.to_array());
    }

    fn witness(&mut self, _: &[PersonId], _: &[PersonId]) {}
}

impl Streets for Town {
    fn free_at(&self, x: f64, y: f64, _: f64) -> Option<[f64; 2]> {
        Some([x, y])
    }

    fn has_street(&self, _: f64, _: f64, _: f64) -> bool {
        true
    }
}

impl City for Town {
    fn gun_sound(&mut self, heard: Heard, _: &mut dyn Random) {
        let Heard { weapon, loudness, pan, tone, delay, .. } = heard;
        self.notes.push(Note::Text("sound".to_owned()));
        self.note(weapon.map_or("", |weapon| weapon.key()), &[loudness, pan, tone.unwrap_or(0.0), delay]);
    }

    fn whizz(&mut self, _: f64, _: f64) {}
}

impl JetTown for Town {
    fn nearby(&self, _: Vec3) -> Vec<Target> {
        Vec::new()
    }
}
