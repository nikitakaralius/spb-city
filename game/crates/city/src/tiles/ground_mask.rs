//! Маска земли плитки: картинка сверху, где цветом записано, что под ногами.
//! Красный: трава, зелёный: асфальт дворов, синий: дорожки и плитка, чёрный: тротуар и мостовая.

mod nested_greens;

use canvas::{Blend, Canvas, LineCap, LineJoin};
use shared::city::{GreenPolygon, TILE_SIZE, hash01, tile_index_at};
use shared::geometry::Rgb;
use shared::js::{max, round};
use shared::landmarks::nevsky_bridge::ramp_footprint;
use shared::math::length2;

use super::{
    CityPlan, GroundArea, MASK_CLEARINGS, TileLot, is_sleeping_district, parking_spots, road_segments, tile_origin, touches_bridge_approach,
};
use crate::geometry::houses::{CanopyKind, House, Ring, describe_canopy, entrance_spots, outline_metrics};
use crate::landmarks::city_landmarks::new_metro_sites::CONSTRUCTION_BOUNDS;
use crate::landmarks::summer_garden::{garden_mask_layers, overlaps_summer_garden};
use crate::places::{YardPlot, draw_yards};

pub(super) use nested_greens::{has_nested_green, ring_area};

const GRASS: &str = "rgb(255,0,0)";
const YARD: &str = "rgb(0,255,0)";
const PATH: &str = "rgb(0,0,255)";
const PAVED: &str = "rgb(0,0,0)";

/// Здесь землю рисует сам памятник: меньший угол и больший.
const CUTOUTS: [[f64; 4]; 2] = [[317.0, -10675.0, 365.0, -10626.0], [319.0, -10754.0, 363.0, -10675.0]];

/// Дальше этого от центра земля по умолчанию трава, ближе: асфальт.
const CENTER_RADIUS: f64 = 4600.0;

/// Насколько подробно рисовать.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskDetail {
    /// Для вида издали: дороги и машины на стоянках прямо в маске.
    Far,
    /// Для улицы: подходы к подъездам, остальное поверх рисуют сетки.
    Near,
}

/// Точки по кругу или подряд: `f32` карты становятся `f64`.
pub(super) fn points_of(flat: &[f32]) -> impl ExactSizeIterator<Item = [f64; 2]> + Clone {
    flat.as_chunks::<2>().0.iter().map(|point| point.map(f64::from))
}

struct Painter<'a> {
    canvas: &'a mut Canvas,
    plan: &'a CityPlan,
    tile: usize,
    origin: [f64; 2],
    /// Точек картинки на метр.
    scale: f64,
    detail: MaskDetail,
    is_outskirts: bool,
}

/// Чистый холст с настройками по умолчанию.
pub(crate) fn wipe(canvas: &mut Canvas) {
    canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    canvas.set_global_alpha(1.0);
    canvas.clear_rect(0.0, 0.0, f64::from(canvas.width()), f64::from(canvas.height()));
}

/// Рисует маску во весь холст и отдаёт её точки: по четыре байта, первая строка северная.
pub fn paint_ground_mask(canvas: &mut Canvas, plan: &CityPlan, tile: usize, yards: &[YardPlot], detail: MaskDetail) -> Vec<u8> {
    let origin = tile_origin(tile);
    let scale = f64::from(canvas.width()) / TILE_SIZE;
    let is_outskirts = length2(origin[0] + 250.0, origin[1] + 250.0) > CENTER_RADIUS;
    wipe(canvas);
    Painter { canvas, plan, tile, origin, scale, detail, is_outskirts }.paint(yards);
    canvas.image_data().data
}

impl Painter<'_> {
    fn paint(&mut self, yards: &[YardPlot]) {
        let [left, bottom] = self.origin;
        let scale = self.scale;
        self.canvas.set_transform(scale, 0.0, 0.0, -scale, -left * scale, (bottom + TILE_SIZE) * scale);
        self.canvas.set_fill_style(if self.is_outskirts { "rgb(210,0,0)" } else { PAVED });
        self.canvas.fill_rect(left, bottom, TILE_SIZE, TILE_SIZE);
        self.canvas.set_line_join(LineJoin::Round);
        self.canvas.set_line_cap(LineCap::Round);
        if self.is_outskirts {
            self.paint_outskirts();
        } else {
            self.paint_center();
            draw_yards(self.canvas, yards, GRASS, PATH);
        }
        self.paint_block_yards();
        self.paint_areas(0);
        self.paint_greens();
        self.paint_landmarks();
        self.paint_paths();
        self.paint_construction();
        self.paint_around_panel_houses();
        self.paint_lots();
        if self.detail == MaskDetail::Near {
            self.paint_entrances();
        }
        self.paint_houses();
        self.paint_canopies();
        if self.detail == MaskDetail::Far {
            self.paint_roads();
        }
        self.paint_water();
    }

    fn trace(&mut self, points: impl IntoIterator<Item = [f64; 2]>) {
        for (i, [x, y]) in points.into_iter().enumerate() {
            if i == 0 {
                self.canvas.move_to(x, y);
            } else {
                self.canvas.line_to(x, y);
            }
        }
    }

    fn trace_ring(&mut self, points: impl IntoIterator<Item = [f64; 2]>) {
        self.trace(points);
        self.canvas.close_path();
    }

    fn stroke_line(&mut self, points: impl IntoIterator<Item = [f64; 2]>, width: f64) {
        self.canvas.set_line_width(width);
        self.canvas.begin_path();
        self.trace(points);
        self.canvas.stroke();
    }

    /// Дома плиток три на три вокруг, ряд за рядом.
    fn houses_around(&self) -> Vec<House<'_>> {
        let [x, y] = self.origin.map(|v| v + 250.0);
        let places = [-1.0, 0.0, 1.0].into_iter().flat_map(|row| [-1.0, 0.0, 1.0].map(|column| [column, row]));
        let tiles = places.filter_map(|[column, row]| tile_index_at(x + column * TILE_SIZE, y + row * TILE_SIZE));
        tiles.flat_map(|tile| self.plan.buildings_in(tile)).map(|number| self.plan.house(number)).collect()
    }

    fn paint_outskirts(&mut self) {
        self.canvas.set_stroke_style(PAVED);
        for road in self.plan.roads_in(self.tile).filter(|road| (1..5).contains(&road.class)) {
            self.stroke_line(points_of(&road.points), road.width + 5.5);
        }
    }

    fn paint_center(&mut self) {
        let [left, bottom] = self.origin;
        self.canvas.set_fill_style(YARD);
        self.canvas.fill_rect(left, bottom, TILE_SIZE, TILE_SIZE);
        self.canvas.set_stroke_style(PAVED);
        for road in self.plan.roads_in(self.tile).filter(|road| (1..5).contains(&road.class)) {
            self.stroke_line(points_of(&road.points), road.width + if road.class < 4 { 30.0 } else { 15.0 });
        }
        for [x, y, radius] in MASK_CLEARINGS {
            self.canvas.set_fill_style(PAVED);
            self.canvas.begin_path();
            self.canvas.arc(x, y, radius, 0.0, 7.0);
            self.canvas.fill();
        }
    }

    /// Кварталы многоэтажек: маленькие асфальтом целиком, в больших полоса вокруг домов.
    fn paint_block_yards(&mut self) {
        let lots: Vec<&TileLot> = self.plan.lots.in_tile(self.tile).filter(|item| item.lot.kind == 3).collect();
        if lots.is_empty() {
            return;
        }
        let outlines: Vec<Ring> =
            self.houses_around().into_iter().filter(|house| house.base() < 2.0).map(|house| house.outline()).collect();
        self.canvas.set_stroke_style(YARD);
        self.canvas.set_fill_style(YARD);
        for TileLot { lot, .. } in lots {
            self.canvas.save();
            self.canvas.begin_path();
            self.trace_ring(lot.outline.iter().copied());
            if lot.length * lot.width < 16000.0 {
                self.canvas.fill();
            } else {
                self.canvas.clip();
                self.canvas.set_line_width(34.0);
                self.canvas.begin_path();
                for outline in &outlines {
                    self.trace_ring(outline.iter().copied());
                }
                self.canvas.stroke();
            }
            self.canvas.restore();
        }
    }

    /// Площади и набережные слоя, у каждой следом её дыры.
    fn paint_areas(&mut self, layer: u8) {
        let areas: Vec<&GroundArea> = self.plan.ground_areas.in_tile(self.tile).collect();
        let mut rest = areas.as_slice();
        while let Some((area, after)) = rest.split_first() {
            rest = after;
            if area.is_hole || area.layer != layer {
                continue;
            }
            let [x, y] = area.outline[0];
            let is_dark = length2(x - 405.0, y + 9680.0) < 190.0 || length2(x - 2215.0, y - 1695.0) < 200.0;
            let color = area.mask_color.map(|[r, g, b]| format!("rgb({r},{g},{b})"));
            self.canvas.set_fill_style(color.as_deref().unwrap_or(if is_dark { "rgb(50,0,50)" } else { "rgb(50,0,0)" }));
            self.canvas.begin_path();
            self.trace_ring(area.outline.iter().copied());
            let hole_count = rest.iter().take_while(|next| next.is_hole).count();
            let (holes, after) = rest.split_at(hole_count);
            holes.iter().for_each(|hole| self.trace_ring(hole.outline.iter().copied()));
            rest = after;
            self.canvas.fill_even_odd();
        }
    }

    fn green_color(&self, green: &GreenPolygon) -> &'static str {
        let [left, bottom] = self.origin;
        match green.kind {
            4 if left < -4600.0 && (1000.0..3000.0).contains(&bottom) => "rgb(0,50,255)",
            4 => PATH,
            5 if has_nested_green(self.plan, self.tile, green) => PATH,
            5 => "rgb(150,60,40)",
            6 => YARD,
            _ => GRASS,
        }
    }

    fn paint_greens(&mut self) {
        let plan = self.plan;
        let mut rest = plan.city.greens.get(&self.tile).map_or(&[][..], Vec::as_slice);
        while let Some((green, after)) = rest.split_first() {
            rest = after;
            if green.is_hole {
                continue;
            }
            self.canvas.set_fill_style(self.green_color(green));
            self.canvas.begin_path();
            self.trace_ring(points_of(&green.outline));
            let hole_count = rest.iter().take_while(|next| next.is_hole).count();
            let (holes, after) = rest.split_at(hole_count);
            holes.iter().for_each(|hole| self.trace_ring(points_of(&hole.outline)));
            rest = after;
            self.canvas.fill_even_odd();
        }
    }

    /// Летний сад, съезд моста Александра Невского и места памятников.
    fn paint_landmarks(&mut self) {
        let [left, bottom] = self.origin;
        if overlaps_summer_garden(left, bottom, TILE_SIZE) {
            for (color, paths) in garden_mask_layers() {
                self.canvas.set_fill_style(css(color));
                for path in paths {
                    self.canvas.begin_path();
                    self.trace_ring(path.iter().copied());
                    self.canvas.fill();
                }
            }
        }
        if touches_bridge_approach(self.origin) {
            self.canvas.set_fill_style(PAVED);
            self.canvas.begin_path();
            self.trace_ring(ramp_footprint().as_chunks::<2>().0.iter().copied());
            self.canvas.fill();
        }
        for [x0, y0, x1, y1] in CUTOUTS {
            if x0 < left + TILE_SIZE && x1 > left && y0 < bottom + TILE_SIZE && y1 > bottom {
                self.canvas.set_fill_style(PAVED);
                self.canvas.fill_rect(x0, y0, x1 - x0, y1 - y0);
            }
        }
    }

    /// Дорожки. Тропинки в центре видны только на газонах, на окраине только вне площадей.
    fn paint_paths(&mut self) {
        let plan = self.plan;
        let [left, bottom] = self.origin;
        let has_areas = plan.ground_areas.in_tile(self.tile).next().is_some();
        let is_clipped = !self.is_outskirts || has_areas;
        if is_clipped {
            self.canvas.save();
            self.canvas.begin_path();
        }
        if !self.is_outskirts {
            for green in plan.city.greens.get(&self.tile).into_iter().flatten() {
                self.trace_ring(points_of(&green.outline));
            }
            self.canvas.clip();
        } else if has_areas {
            self.canvas.rect(left - 9.0, bottom - 9.0, TILE_SIZE + 18.0, TILE_SIZE + 18.0);
            for area in plan.ground_areas.in_tile(self.tile).filter(|area| area.layer == 0) {
                self.trace_ring(area.outline.iter().copied());
            }
            self.canvas.clip_even_odd();
        }
        let thinnest = 1.2 / self.scale;
        for path in plan.paths.in_tile(self.tile).filter(|path| path.kind == 0) {
            self.canvas.set_stroke_style(PATH);
            self.stroke_line(path.points(), max(2.0, thinnest));
        }
        if is_clipped {
            self.canvas.restore();
        }
        self.paint_areas(1);
        for path in plan.paths.in_tile(self.tile).filter(|path| path.kind != 0) {
            let (color, width) = match path.kind {
                1 => (PAVED, 5.0),
                2 => (YARD, 3.2),
                3 => (YARD, 4.2),
                _ => (PATH, 2.0),
            };
            self.canvas.set_stroke_style(color);
            self.stroke_line(path.points(), max(width, thinnest));
        }
    }

    fn paint_construction(&mut self) {
        let [left, bottom] = self.origin;
        let [x0, y0, x1, y1] = CONSTRUCTION_BOUNDS;
        if x0 < left + TILE_SIZE && x1 > left && y0 < bottom + TILE_SIZE && y1 > bottom {
            self.canvas.set_fill_style("rgb(0,70,150)");
            self.canvas.fill_rect(x0, y0, x1 - x0, y1 - y0);
            self.canvas.fill_rect((x0 + x1) / 2.0 - 4.0, y1, 8.0, 17.0);
        }
    }

    /// Отмостка вокруг панельных домов спальных районов.
    fn paint_around_panel_houses(&mut self) {
        if !is_sleeping_district(self.origin[0] + 250.0, self.origin[1] + 250.0) {
            return;
        }
        let is_panel = |house: &House<'_>| house.style() == 3 && house.base() < 2.0 && house.facade_kind() == 7;
        let outlines: Vec<Ring> = self.houses_around().into_iter().filter(is_panel).map(|house| house.outline()).collect();
        self.canvas.set_stroke_style(PAVED);
        self.canvas.set_line_width(11.0);
        self.canvas.begin_path();
        outlines.iter().for_each(|outline| self.trace_ring(outline.iter().copied()));
        self.canvas.stroke();
    }

    /// Детские площадки и стоянки, на стоянках издали видны машины.
    fn paint_lots(&mut self) {
        for TileLot { lot, .. } in self.plan.lots.in_tile(self.tile).filter(|item| item.lot.kind != 3) {
            self.canvas.set_fill_style(if lot.kind == 0 { YARD } else { PATH });
            self.canvas.begin_path();
            self.trace_ring(lot.outline.iter().copied());
            self.canvas.fill();
            if self.detail == MaskDetail::Near || lot.kind != 0 {
                continue;
            }
            let share = if lot.length * lot.width > 3500.0 { 0.3 } else { 0.5 };
            for spot in parking_spots(lot) {
                let ([x, y], [dx, dy]) = (spot.at, spot.direction);
                let roll = hash01(round(x * 4.0), round(y * 4.0));
                if roll >= share || (roll * 61.0) % 1.0 >= 0.62 {
                    continue;
                }
                let corner =
                    |[along, across]: [f64; 2]| [x + dx * 2.3 * along - dy * 1.2 * across, y + dy * 2.3 * along + dx * 1.2 * across];
                self.canvas.set_fill_style(if (roll * 31.0) % 1.0 < 0.7 { PAVED } else { "rgb(0,60,190)" });
                self.canvas.begin_path();
                self.trace([[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].map(corner));
                self.canvas.fill();
            }
        }
    }

    /// Асфальт у подъездов: пятачок, подход и дорожка вдоль стены.
    fn paint_entrances(&mut self) {
        let plan = self.plan;
        let houses = plan.buildings_in(self.tile);
        if houses.is_empty() {
            return;
        }
        let roads = road_segments(plan.roads_in(self.tile));
        self.canvas.set_stroke_style(YARD);
        self.canvas.set_line_cap(LineCap::Butt);
        for entrance in houses.flat_map(|number| entrance_spots(plan.house(number), &roads)) {
            let ([x, y], [dx, dy]) = (entrance.at, entrance.direction);
            let out = |distance: f64| [x + dy * distance, y + -dx * distance];
            self.stroke_line([[x, y], out(3.0)], 4.4);
            self.stroke_line([[x, y], out(9.0)], 1.9);
            self.stroke_line([[x - dx * 9.0, y - dy * 9.0], [x + dx * 9.0, y + dy * 9.0]], 2.6);
        }
        self.canvas.set_line_cap(LineCap::Round);
    }

    fn paint_houses(&mut self) {
        let plan = self.plan;
        let houses = plan.buildings_in(self.tile);
        if houses.is_empty() {
            return;
        }
        self.canvas.set_fill_style(PAVED);
        self.canvas.set_stroke_style(PAVED);
        self.canvas.set_line_width(2.6);
        self.canvas.begin_path();
        for house in houses.map(|number| plan.house(number)).filter(|house| house.base() <= 2.0) {
            self.trace_ring(house.outline());
        }
        self.canvas.fill();
        if self.is_outskirts {
            self.canvas.stroke();
        }
    }

    /// Асфальт под навесами заправок и площадок.
    fn paint_canopies(&mut self) {
        let plan = self.plan;
        let is_canopy = |&number: &usize| plan.city.buildings.flags[number] & 2 != 0 && plan.house(number).base() < 4.0;
        for number in plan.buildings_in(self.tile).filter(is_canopy) {
            let house = plan.house(number);
            let rings = house.rings();
            let metrics = outline_metrics(&rings[0]);
            if metrics.area < 45.0 {
                continue;
            }
            let kind = describe_canopy(plan, house, &rings, self.tile, &metrics).kind;
            let color = if kind == CanopyKind::Platform { PAVED } else { YARD };
            self.canvas.set_stroke_style(color);
            self.canvas.set_fill_style(color);
            self.canvas.set_line_width(if kind == CanopyKind::FuelStation { 9.0 } else { 1.0 });
            self.canvas.begin_path();
            self.trace_ring(rings[0].iter().copied());
            self.canvas.fill();
            self.canvas.stroke();
        }
    }

    fn paint_roads(&mut self) {
        self.canvas.set_stroke_style(YARD);
        for road in self.plan.roads_in(self.tile).filter(|road| road.class < 6) {
            if road.heights.as_ref().is_none_or(|heights| heights.iter().all(|&height| height <= 1.0)) {
                self.stroke_line(points_of(&road.points), road.width);
            }
        }
    }

    fn paint_water(&mut self) {
        let plan = self.plan;
        let Some(ponds) = plan.city.water.get(&self.tile) else { return };
        self.canvas.set_global_composite_operation(Blend::Lighten);
        self.canvas.set_fill_style("rgb(0,0,60)");
        self.canvas.begin_path();
        ponds.iter().for_each(|pond| self.trace_ring(points_of(&pond.outline)));
        self.canvas.fill_even_odd();
        self.canvas.set_global_composite_operation(Blend::SourceOver);
    }
}

fn css([r, g, b]: Rgb) -> String {
    format!("rgb({r},{g},{b})")
}

/// Точки маски в формат видеокарты: по пять бит на цвет и единица в прозрачности.
pub(super) fn pack_mask(pixels: &[u8]) -> Vec<u16> {
    let channel = |value: u8, shift: u32| u16::from(value >> 3) << shift;
    pixels.as_chunks::<4>().0.iter().map(|&[r, g, b, _]| channel(r, 11) | channel(g, 6) | channel(b, 1) | 1).collect()
}
