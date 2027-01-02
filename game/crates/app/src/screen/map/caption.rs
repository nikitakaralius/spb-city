//! Подписи рядом с миникартой: где игрок и перед каким он домом.

use shared::js::{clamp, cos, round, sin};
use shared::math::length2;
use shared::motion::PlayerMode;
use world::physics::ground::CityGround;

use crate::viewpoints::VIEWPOINTS;

/// Выше этого показывают высоту, а не улицу.
const SKY: f64 = 90.0;
/// Дальше от дороги её название уже ни при чём.
const USUAL_REACH: f64 = 45.0;
const VIEWPOINT_REACH: f64 = 130.0;

/// Улица и дом.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caption {
    pub street: String,
    pub house: String,
}

/// Что известно об игроке, кроме карты города.
#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    pub at: [f64; 2],
    pub yaw: f64,
    pub height: f64,
    pub mode: PlayerMode,
    /// Метров до края города снаружи, внутри ноль.
    pub outside: f64,
    pub water_level: f64,
    /// Станция или перегон и что под ними, если игрок в метро.
    pub metro: Option<[String; 2]>,
}

/// Название улицы в адресе не повторяется, если оно уже стоит строкой выше.
fn format_address(place: &str, address: &str, details: &str) -> String {
    let own = address.strip_prefix(place).and_then(|rest| rest.strip_prefix(", ")).filter(|_| !place.is_empty());
    let address = own.map_or_else(|| address.to_owned(), |number| format!("дом {}", spell_letter(number)));
    [address.as_str(), details].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// «12лит.А» становится «12 лит. А».
fn spell_letter(number: &str) -> String {
    let Some(at) = number.find("лит") else { return number.to_owned() };
    let before = &number[..at];
    let after = &number[at + "лит".len()..];
    let after = after.strip_prefix('.').unwrap_or(after);
    format!("{} лит. {}", before.strip_suffix(' ').unwrap_or(before), after.strip_prefix(' ').unwrap_or(after))
}

pub fn describe(ground: &CityGround, walker: &Walker) -> Caption {
    let [x, y] = walker.at;
    let is_outside = walker.outside > 0.0;
    let street = |reach: f64| ground.street_name(x, y, reach).map(str::to_owned);
    let place = match (&walker.metro, walker.mode) {
        (Some([name, _]), _) => Some(name.clone()),
        (_, PlayerMode::Roof) => Some("На крыше".to_owned()),
        (_, PlayerMode::Top) => Some("Колоннада Исаакиевского собора".to_owned()),
        (_, PlayerMode::Boat) if walker.water_level < 0.9 || ground.is_water(x, y) => Some(water_name(ground, walker.at).to_owned()),
        _ => street(USUAL_REACH)
            .or_else(|| {
                let near = VIEWPOINTS.iter().find(|place| length2(place.x - x, place.y - y) < VIEWPOINT_REACH);
                near.map(|place| place.name.to_owned())
            })
            .or_else(|| street(VIEWPOINT_REACH)),
    }
    .unwrap_or_default();
    let front = || ground.address_in_front(x, y, walker.yaw).map_or_else(Default::default, |found| [found.street, found.name]);
    let house = match (&walker.metro, walker.mode) {
        (Some([_, details]), _) => details.clone(),
        (_, PlayerMode::Roof) => {
            let [address, name] = front();
            let address = if address.is_empty() { street(USUAL_REACH).unwrap_or_default() } else { address };
            [name, address].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
        }
        (_, PlayerMode::Boat) if walker.water_level <= 0.9 || ground.is_water(x, y) => String::new(),
        (_, PlayerMode::Walk | PlayerMode::Tram | PlayerMode::Boat) => {
            let [address, name] = front();
            format_address(&place, &address, &name)
        }
        _ => String::new(),
    };
    let is_airborne = matches!(walker.mode, PlayerMode::Fly | PlayerMode::Plane | PlayerMode::Glide);
    let street = if is_airborne && walker.height > SKY {
        format!("{}{}", round(walker.height), if is_outside { " м над полями" } else { " м над городом" })
    } else if place.is_empty() && is_outside && !ground.is_water(x, y) {
        "За городом".to_owned()
    } else {
        place
    };
    Caption { street, house }
}

/// Как зовётся вода под катером.
pub fn water_name(ground: &CityGround, [x, y]: [f64; 2]) -> &str {
    const GULF: &str = "Финский залив";
    let city = &ground.city;
    let is_open = (0..8).map(|step| f64::from(step) * 0.785).all(|angle| ground.is_water(x + cos(angle) * 46.0, y + sin(angle) * 46.0));
    if is_open && x < -5300.0 {
        return GULF;
    }
    let (mut nearest, mut name) = (1e9, "");
    for line in &city.water_lines {
        let own = city.name(line.name_index);
        if is_open && !own.contains("Нев") {
            continue;
        }
        for piece in line.points.windows(4).step_by(2) {
            let (from, to) = ([piece[0], piece[1]].map(f64::from), [piece[2], piece[3]].map(f64::from));
            let along = [to[0] - from[0], to[1] - from[1]];
            let length = along[0] * along[0] + along[1] * along[1] + 1e-9;
            let t = clamp(((x - from[0]) * along[0] + (y - from[1]) * along[1]) / length, 0.0, 1.0);
            let distance = length2(from[0] + along[0] * t - x, from[1] + along[1] * t - y);
            if distance < nearest {
                (nearest, name) = (distance, own);
            }
        }
    }
    match nearest {
        far if far <= if name.contains("Нев") { 420.0 } else { 130.0 } => name,
        _ if x < -3500.0 => GULF,
        _ => "На катере",
    }
}
