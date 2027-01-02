//! Другие игроки и их полиция как мишени для пуль.

use super::peers::Peer;
use super::protocol::{Mode, PlayerId};
use super::rams::CarOwner;
use crate::people::{Cylinder, Guest, Target, Who};
use crate::shots::PersonId;

const fn who(CarOwner { target, officer }: CarOwner) -> Guest {
    Guest { id: target as u32, officer, is_metal: false, is_seated: false }
}

/// Номер мишени у гостя: самого игрока или его полицейского.
pub fn person_of(owner: CarOwner) -> PersonId {
    Who::Player(who(owner)).into()
}

/// Кто за этой мишенью. Ничего, если это человек своей игры.
pub fn guest_of(person: PersonId) -> Option<CarOwner> {
    match person.into() {
        Who::Player(Guest { id, officer, .. }) => Some(CarOwner { target: id as PlayerId, officer }),
        Who::Man(_) => None,
    }
}

fn target(guest: Guest, body: Cylinder) -> Target {
    Target { who: Who::Player(guest), body, is_down: false, is_grazed: false }
}

/// Полицейский другого игрока.
pub(super) fn officer(owner: CarOwner, body: Cylinder) -> Target {
    target(who(owner), body)
}

/// Часть сидящего тела: шар с серединой в этой точке карты.
pub(super) fn seated_part(id: PlayerId, [x, y, height]: [f64; 3], radius: f64) -> Target {
    let guest = Guest { is_seated: true, ..who(CarOwner { target: id, officer: 0 }) };
    target(guest, Cylinder { x, z: -y, bottom: height - radius, height: 2.0 * radius, radius })
}

/// Самолёт другого игрока: в пилота отдельно не целятся.
pub fn plane(peer: &Peer) -> Option<Target> {
    let place = peer.place;
    let guest = Guest { is_metal: true, ..who(CarOwner { target: peer.id, officer: 0 }) };
    let body = Cylinder { x: place.x, z: -place.y, bottom: place.height + 0.5, height: 2.8, radius: 3.4 };
    (place.mode == Mode::Jet && peer.is_alive()).then(|| target(guest, body))
}
