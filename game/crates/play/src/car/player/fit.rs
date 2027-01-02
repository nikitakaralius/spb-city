use shared::driving::vehicles::VehicleProfile;
use shared::js::{cos, sin};
use world::physics::contacts::Hit;

use crate::car::obstacles::CarStreet;

/// Место кузова: точка, курс и высота земли.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarSpot {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub ground: f64,
}

/// Чем занято место.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Blocked {
    #[default]
    Free,
    /// Стена, столб или обрыв.
    Solid,
    Car,
}

/// Обрыв или ступенька, на которую колесо не заедет.
pub(super) fn is_drop_or_step(street: &CarStreet<'_>, x: f64, y: f64, ground: f64) -> bool {
    street.height(x, y, ground + 0.35).is_none_or(|height| height < ground - 0.8 || height > ground + 0.78)
}

pub(super) fn is_wheel_over_edge(street: &CarStreet<'_>, profile: &VehicleProfile, spot: CarSpot) -> bool {
    let (s, c) = (sin(spot.heading), cos(spot.heading));
    profile
        .wheels()
        .iter()
        .any(|&[across, along]| is_drop_or_step(street, spot.x + s * along + c * across, spot.y + c * along - s * across, spot.ground))
}

/// Касания всех кругов кузова: каждый шире или уже своего на `margin`.
fn touches<'a, 's>(
    street: &'a CarStreet<'s>,
    profile: &VehicleProfile,
    spot: CarSpot,
    margin: f64,
) -> impl Iterator<Item = Hit> + use<'a, 's> {
    let (s, c) = (sin(spot.heading), cos(spot.heading));
    profile.hull().into_iter().map(move |circle| {
        let (x, y) = (spot.x + s * circle.along + c * circle.side, spot.y + c * circle.along - s * circle.side);
        street.obstacles.contacts.press(x, y, circle.radius + margin).hit
    })
}

/// Встанет ли машина сюда целиком.
pub(super) fn can_place(street: &mut CarStreet<'_>, profile: &VehicleProfile, spot: CarSpot) -> bool {
    street.collect([spot.x, spot.y], spot.ground, 4.0, None);
    let is_free = touches(street, profile, spot, 0.12).all(|hit| hit == Hit::Nothing);
    is_free && !is_wheel_over_edge(street, profile, spot)
}

/// Во что упрётся кузов на этом месте.
pub(super) fn blocked_at(street: &mut CarStreet<'_>, profile: &VehicleProfile, spot: CarSpot) -> Blocked {
    street.collect([spot.x, spot.y], spot.ground, 4.0, None);
    let worst = touches(street, profile, spot, -0.03).map(|hit| match hit {
        Hit::Nothing => Blocked::Free,
        Hit::Solid => Blocked::Solid,
        Hit::Car(_) => Blocked::Car,
    });
    match worst.max().unwrap_or_default() {
        Blocked::Free if is_wheel_over_edge(street, profile, spot) => Blocked::Solid,
        worst => worst,
    }
}
