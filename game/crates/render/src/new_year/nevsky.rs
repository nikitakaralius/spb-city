//! Перетяжки с фигурами поперёк Невского и нити над пешеходными улицами рядом.

use super::garland::{BulbColor, BulbMode, GarlandBuilder, METAL, Strand, THIN_WIRE, WIRE, sag_line};
use super::motifs::add_motif;
use shared::city::{City, Road, hash01};
use shared::js;

/// Высота фигур над мостовой.
const MOTIF_HEIGHT: f64 = 10.2;
const SIDE_STREETS: [&str; 5] =
    ["Малая Конюшенная улица", "улица Рубинштейна", "Большая Конюшенная улица", "Думская улица", "Караванная улица"];

/// Точка на улице и куда улица идёт.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StreetPoint {
    place: [f64; 2],
    direction: [f64; 2],
}

/// Нить над боковой улицей.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SideStrand {
    at: StreetPoint,
    /// которая на своей улице, с единицы
    number: u32,
    is_festive: bool,
}

/// Что стоит на карте: упирается ли точка в дом или памятник.
pub(super) type IsBlocked<'a> = &'a dyn Fn(f64, f64) -> bool;

impl StreetPoint {
    /// Сколько метров до стены слева (1) или справа (-1). Если стены нет, ноль.
    fn distance_to_wall(&self, side: f64, reach: f64, is_blocked: IsBlocked) -> f64 {
        let Self { place: [x, y], direction: [dx, dy] } = *self;
        let (dx, dy) = (-dy * side, dx * side);
        let mut distance = 5.;
        while distance < reach {
            if is_blocked(x + dx * distance, y + dy * distance) {
                return distance;
            }
            distance += 0.75;
        }
        0.
    }

    fn angle(&self) -> f64 {
        js::atan2(self.direction[1], self.direction[0])
    }
}

/// Точки вдоль дороги через каждые step метров на каждом отрезке.
fn walk(road: &Road, shortest: f64, first: f64, spare: f64, step: f64) -> impl Iterator<Item = StreetPoint> + '_ {
    (1..road.point_count()).flat_map(move |index| {
        let (from, to) = (road.point(index - 1), road.point(index));
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = js::hypot(&[dx, dy]);
        let steps = std::iter::successors(Some(first), move |walked| Some(walked + step));
        steps.take_while(move |&walked| length >= shortest && walked < length - spare).map(move |walked| StreetPoint {
            place: [from[0] + dx * walked / length, from[1] + dy * walked / length],
            direction: [dx / length, dy / length],
        })
    })
}

fn name_index(city: &City, name: &str) -> usize {
    city.names.iter().position(|other| other == name).map_or(0, |index| index + 1)
}

/// Места перетяжек вдоль Невского.
pub(super) fn nevsky_spans(city: &City) -> Vec<StreetPoint> {
    let nevsky = name_index(city, "Невский проспект");
    let is_nevsky = |road: &&Road| road.name_index == nevsky && !road.is_bridge && road.class <= 4 && road.width >= 11.;
    let mut spans: Vec<StreetPoint> = Vec::new();
    for point in city.roads.iter().filter(is_nevsky).flat_map(|road| walk(road, 0., 3., 0., 6.)) {
        let [x, y] = point.place;
        let is_near = |span: &StreetPoint| js::hypot(&[span.place[0] - x, span.place[1] - y]) < 58.;
        if (240. ..=2480.).contains(&x) && !spans.iter().any(is_near) {
            spans.push(point);
        }
    }
    spans
}

/// Нити над боковыми улицами.
pub(super) fn side_strands(city: &City) -> Vec<SideStrand> {
    let hang = |street: &'static str| {
        let (index, allows_paths) = (name_index(city, street), street.contains("Малая"));
        let is_festive = street.contains("Рубин") || street.contains("Думск");
        let roads = city.roads.iter().filter(move |road| road.name_index == index && !road.is_bridge && (road.class <= 4 || allows_paths));
        let points = roads.flat_map(|road| walk(road, 9., 4., 3., 11.));
        points.zip(1..).map(move |(at, number)| SideStrand { at, number, is_festive })
    };
    SIDE_STREETS.into_iter().flat_map(hang).collect()
}

/// Сторона перетяжки: сколько до опоры и нужен ли столб.
#[derive(Clone, Copy, Debug)]
struct Side {
    width: f64,
    needs_pole: bool,
}

/// Опоры слева и справа. None: стен нет вовсе, крепить не к чему.
fn measure_sides(span: &StreetPoint, is_blocked: IsBlocked) -> Option<[Side; 2]> {
    let mut sides = [1., -1.].map(|side| {
        let width = span.distance_to_wall(side, 36., is_blocked);
        if width > 8. { Side { width, needs_pole: false } } else { Side { width: 0., needs_pole: true } }
    });
    if sides.iter().all(|side| side.needs_pole) {
        return None;
    }
    for at in 0..2 {
        if sides[at].needs_pole {
            sides[at].width = js::max(16., 37. - sides[1 - at].width);
        }
    }
    Some(sides)
}

/// Вешает перетяжку. Если крепить не к чему, отвечает false.
pub(super) fn add_nevsky_garland(garland: &mut GarlandBuilder, span: &StreetPoint, number: u32, is_blocked: IsBlocked) -> bool {
    let Some([left, right]) = measure_sides(span, is_blocked) else { return false };
    let StreetPoint { place: [x, y], direction: [dx, dy] } = *span;
    let shift = (left.width - right.width) / 2.;
    let half = (left.width + right.width) / 2.;
    garland.set_origin([x + -dy * shift, y + dx * shift], span.angle());
    for (support, side) in [(left, -1.), (right, 1.)] {
        if support.needs_pole {
            let z = side * half;
            garland.mesh.bar([0., 0., z], [0., MOTIF_HEIGHT + 7.6, z], 0.13, METAL, [52., 55., 60.]).round(0., z, 0.25);
        }
    }
    add_motif(garland, number, MOTIF_HEIGHT);
    let top = MOTIF_HEIGHT + 7.2;
    garland.add_wire(&sag_line([0., top, -half], [0., top, half], 0.9, 8), WIRE);
    add_guy_lines(garland, half, number);
    let bottom = MOTIF_HEIGHT - 0.3;
    garland.add_wire(&[[0., bottom, -half], [0., bottom, half]], THIN_WIRE);
    true
}

/// Растяжки с лампочками и свисающие с них нити.
fn add_guy_lines(garland: &mut GarlandBuilder, half: f64, number: u32) {
    let number = f64::from(number);
    for side in [1., -1.] {
        let line = sag_line([0., MOTIF_HEIGHT + 7., side * half], [0., MOTIF_HEIGHT + 1.2, side * 10.6], 0.8, 8);
        garland.add_wire(&line, WIRE);
        garland.hang(&line, Strand::default().gap(0.45).mode(BulbMode::Blinking));
        for i in (0..7).map(f64::from) {
            let t = (i + 0.5) / 7.;
            let z = side * (half + (10.6 - half) * t);
            let y = MOTIF_HEIGHT + 7. - 5.8 * t - 3.2 * t * (1. - t);
            let strand = Strand::of(BulbColor::Cold).gap(0.26).falling(-0.25).phase(hash01(number, i + 9.));
            garland.hang(&[[0., y, z], [0., y - 1.3 - 1.1 * hash01(number, i), z]], strand);
        }
    }
}

pub(super) fn add_side_strand(garland: &mut GarlandBuilder, SideStrand { at, number, is_festive }: &SideStrand, is_blocked: IsBlocked) {
    let left = at.distance_to_wall(1., 17., is_blocked);
    let right = at.distance_to_wall(-1., 17., is_blocked);
    if left == 0. || right == 0. {
        return;
    }
    garland.set_origin(at.place, at.angle());
    let height = 8.4 + 0.5 * f64::from(number % 2);
    let line = sag_line([-3., height, -left], [3., height, right], 0.9, 8);
    garland.add_wire(&line, THIN_WIRE);
    garland.hang(&line, Strand::default().gap(0.5).size(0.7));
    if number % 3 == 0 {
        let cross = sag_line([3., height + 0.2, -left], [-3., height + 0.2, right], 0.7, 8);
        garland.add_wire(&cross, THIN_WIRE);
        let strand = Strand::of(BulbColor::Cold).gap(0.55).mode(BulbMode::Blinking);
        let festive = [BulbColor::Pink, BulbColor::Cyan, BulbColor::Gold, BulbColor::Warm];
        let color = |walked: f64| if *is_festive { festive[(walked / 2.) as usize % 4] } else { strand.color };
        garland.hang_colored(&cross, strand, color);
    }
}
