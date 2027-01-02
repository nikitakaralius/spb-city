use shared::js::{atan2, max};
use shared::people::pick_at;
use shared::random::Random;

use super::pedestrians::PedestrianKind;
use super::person::{Act, Person};
use crate::people::clips::Clip;

/// Ставит человека у воды: рыбак или зевака. Отдаёт, встал ли он.
pub fn place_at_water_edge(person: &mut Person, direction: [f64; 2], is_water: &dyn Fn(f64, f64) -> bool, random: &mut dyn Random) -> bool {
    if random.unit() > 0.3 {
        return false;
    }
    let mut distance = 0.6;
    while distance < 5.5 && !is_water(person.x + direction[0] * distance, person.y + direction[1] * distance) {
        distance += 0.3;
    }
    if distance >= 5.5 {
        return false;
    }
    let advance = max(0.0, distance - 1.35);
    let is_fisher = random.unit() < 0.4;
    person.x += direction[0] * advance;
    person.y += direction[1] * advance;
    person.yaw = Some(atan2(direction[0], direction[1]) + (random.unit() - 0.5) * 0.5);
    (person.speed, person.walk_speed) = (0.0, 0.0);
    person.has_own_pace = true;
    person.is_stationary = true;
    let (kind, clip) = if is_fisher {
        (PedestrianKind::Fisher, Clip::Fish)
    } else {
        let kinds =
            [PedestrianKind::Tourist, PedestrianKind::Student, PedestrianKind::Guy, PedestrianKind::Lady, PedestrianKind::DressWoman];
        let kind = *pick_at(&kinds, random.unit());
        (kind, *pick_at(&[Clip::Photo, Clip::Stand, Clip::PhoneStand, Clip::LookUp], random.unit()))
    };
    person.kind = Some(kind);
    person.act = Some(Act::forever(clip));
    true
}
