use shared::city::TILE_SIZE;
use shared::geometry::Rgb;
use shared::js::{atan2, cos, max, min, sin};

use crate::geometry::{TileBox, add_box};
use crate::props::StreetKit;
use crate::tiles::TileMeshBuilder;
use crate::tiles::ground_mask::{has_nested_green, points_of, ring_area};
use crate::tiles::street_tile::site::{Side, Site, is_in_circle};

const PAINT: i16 = 6;
const METAL: i16 = 9;
const GOAL_COLOR: Rgb = [225.0, 226.0, 224.0];

/// Разметка спортплощадок и ворота на тех, что похожи на поле.
pub(super) fn add_sport_pitches(kit: &mut StreetKit<'_>, site: &Site<'_>) {
    const PITCH: u8 = 5;
    for pitch in site.plan.city.greens.get(&site.tile).into_iter().flatten() {
        if pitch.kind != PITCH || pitch.is_hole || has_nested_green(site.plan, site.tile, pitch) {
            continue;
        }
        let points: Vec<[f64; 2]> = points_of(&pitch.outline).collect();
        if ring_area(&points) < 200.0 {
            continue;
        }
        if let Some(angle) = add_outline(kit.decals, site, &points).filter(|_| points.len() <= 6) {
            add_goals(kit.solids, site, &points, angle);
        }
    }
}

/// Обводит площадку. Возвращает направление самой длинной стороны, если площадка не разрезана краем плитки.
fn add_outline(decals: &mut TileMeshBuilder, site: &Site<'_>, points: &[[f64; 2]]) -> Option<f64> {
    let mut is_cut = false;
    let (mut longest, mut angle) = (0.0, 0.0);
    for i in 0..points.len() {
        let (a, b, edge) = (points[i], points[(i + 1) % points.len()], Side::of(points, i));
        if edge.length < 0.3 {
            continue;
        }
        let lies_on_border = |axis: usize| {
            let low = site.origin[axis];
            [low, low + TILE_SIZE].iter().any(|border| (a[axis] - border).abs() < 0.6 && (b[axis] - border).abs() < 0.6)
        };
        if lies_on_border(0) || lies_on_border(1) {
            is_cut = true;
            continue;
        }
        let [dx, dy] = edge.direction;
        if edge.length > longest {
            longest = edge.length;
            angle = atan2(dy, dx);
        }
        let corners = [(a, 0.07), (a, -0.07), (b, -0.07), (b, 0.07)].map(|([x, y], half)| {
            let at = site.local([x - dy * half, y + dx * half], 0.172);
            decals.add_vertex(at, PAINT, [0.0, 1.0, 0.0], [225.0, 228.0, 224.0], [0.0, 0.5])
        });
        let [a, b, c, d] = corners;
        decals.add_quad(a, b, c, d);
    }
    (!is_cut).then_some(angle)
}

fn add_goals(solids: &mut TileMeshBuilder, site: &Site<'_>, points: &[[f64; 2]], angle: f64) {
    let (cos, sin) = (cos(angle), sin(angle));
    let (mut low, mut high) = ([1e9; 2], [-1e9; 2]);
    for &[x, y] in points {
        let turned = [x * cos + y * sin, y * cos - x * sin];
        for axis in 0..2 {
            low[axis] = min(low[axis], turned[axis]);
            high[axis] = max(high[axis], turned[axis]);
        }
    }
    let (length, width, middle) = (high[0] - low[0], high[1] - low[1], (low[1] + high[1]) / 2.0);
    if !(36.0..=125.0).contains(&length) || width < 17.0 || ring_area(points) < length * width * 0.85 {
        return;
    }
    let (half_width, height) = if width > 40.0 { (3.66, 2.44) } else { (2.5, 2.0) };
    let ends = [low[0] + 0.6, high[0] - 0.6];
    let place = |along: f64, across: f64| [along * cos - across * sin, along * sin + across * cos];
    let is_cleared = |&along: &f64| {
        let at = place(along, middle);
        site.plan.clear_spots.iter().any(|spot| is_in_circle(at, [spot.x, spot.y, spot.radius + half_width + 1.0]))
    };
    if ends.iter().any(is_cleared) {
        return;
    }
    for along in ends {
        let mut add_bar = |across: f64, base_y: f64, half: [f64; 2], height: f64| {
            let [x, y] = place(along, across);
            let center = [x - site.origin[0], y - site.origin[1]];
            add_box(solids, &TileBox { center, base_y, angle, half, height, color: GOAL_COLOR, material: METAL });
        };
        add_bar(middle - half_width, 0.1, [0.05, 0.05], height);
        add_bar(middle + half_width, 0.1, [0.05, 0.05], height);
        add_bar(middle, 0.05 + height, [0.05, half_width], 0.1);
    }
}
