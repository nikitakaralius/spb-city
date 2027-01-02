//! Как оружие в руках меняет ходьбу и взгляд.

use super::Weapon;
use crate::parts::player::Hands;
use play::health::PlayerBody;
use play::weapon::city::Bearer;
use play::weapon::lean::Footing;
use play::weapon::pose::Looker;

/// Тот же игрок глазами оружия.
pub fn bearer_of(body: &PlayerBody, is_occupied: bool) -> Bearer {
    let &PlayerBody { mode, stance, lowered, x, y, yaw, pitch, .. } = body;
    Bearer {
        look: Looker { x, y, yaw, pitch },
        feet: body.ground,
        phase: body.bob_phase,
        velocity: [0.; 2],
        is_airborne: body.is_in_air,
        mode,
        footing: Footing { stance, crouched: 0., sliding: 0., lowered },
        is_occupied,
    }
}

impl Hands for Weapon {
    fn walk_speed(&self, body: &PlayerBody) -> f64 {
        self.gun().map_or(1., |gun| gun.walk_speed(&bearer_of(body, self.is_occupied)))
    }

    fn agility(&self, body: &PlayerBody) -> f64 {
        self.gun().map_or(1., |gun| gun.agility(&bearer_of(body, self.is_occupied)))
    }

    fn boost(&self, body: &PlayerBody) -> f64 {
        self.gun().map_or(1., |gun| gun.boost(&bearer_of(body, self.is_occupied)))
    }

    fn look_speed(&self, body: &PlayerBody) -> f64 {
        self.gun().map_or(1., |gun| gun.look_speed(&bearer_of(body, self.is_occupied)))
    }

    fn is_aiming(&self, body: &PlayerBody) -> bool {
        self.gun().is_some_and(|gun| gun.is_aiming(&bearer_of(body, self.is_occupied)))
    }

    fn hold_breath(&mut self, is_on: bool) {
        if let Some(gun) = &mut self.gun {
            gun.hold_breath(is_on);
        }
    }

    fn runs(&mut self, now: f64, body: &PlayerBody, is_wanted: bool, forward: f64) -> bool {
        let bearer = bearer_of(body, self.is_occupied);
        self.gun.as_mut().map_or(is_wanted, |gun| gun.ask_run(now, &bearer, is_wanted, forward))
    }
}
