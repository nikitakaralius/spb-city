use crate::landmarks::city_landmarks::colors::PLASTER_WHITE;
use crate::landmarks::facade_kit::{ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, RoofSlope, WindowOrnament, add_column, build_facade};
use shared::geometry::{MeshBuilder, Rgb, SlabFaces, WallSlab, add_wall_slab};
use shared::js::round;
use shared::math::length2;

/// Цвета, общие с аркой
pub const STAFF_YELLOW: Rgb = [226.0, 186.0, 116.0];
pub const STAFF_GRANITE: Rgb = [134.0, 108.0, 98.0];

const CURVED_FLOORS: [FloorRow; 4] = [
    FloorRow::new(1.2, 1.4, 1.5).under(WindowOrnament::WithoutSill),
    FloorRow::new(5.0, 1.45, 2.9),
    FloorRow::new(11.6, 1.5, 3.6).arched(0.75),
    FloorRow::new(17.3, 1.4, 2.4),
];

const PLAIN_FLOORS: [FloorRow; 4] = [
    FloorRow::new(1.2, 1.4, 1.5).under(WindowOrnament::WithoutSill),
    FloorRow::new(5.0, 1.45, 2.9),
    FloorRow::new(11.4, 1.5, 3.5).under(WindowOrnament::MixedPediments),
    FloorRow::new(17.3, 1.4, 2.4),
];

const STAFF_BELTS: [FacadeBelt; 6] = [
    FacadeBelt::new(3.6, 0.3, 0.16),
    FacadeBelt::new(9.2, 1.0, 0.16),
    FacadeBelt::new(10.2, 0.35, 0.4),
    FacadeBelt::new(20.4, 1.5, 0.14),
    FacadeBelt::new(21.9, 0.45, 0.5),
    FacadeBelt::new(22.35, 0.55, 0.95),
];

const BAY_WIDTH: f64 = 3.35;

const WEST_CURVE: [[f64; 2]; 7] =
    [[69.4, -111.8], [60.2, -117.4], [53.0, -120.8], [45.4, -122.8], [35.6, -124.6], [27.4, -124.8], [18.6, -123.6]];

const EAST_CURVE: [[f64; 2]; 6] = [[112.4, -52.6], [110.4, -62.4], [107.2, -71.2], [102.0, -81.8], [95.2, -91.0], [87.0, -99.2]];

fn staff_style(floor_rows: &[FloorRow], slope: RoofSlope) -> FacadeSpec<'_> {
    FacadeSpec {
        wall_height: 24.3,
        depth: 0.8,
        wall_color: STAFF_YELLOW,
        plinth: Some((3.6, STAFF_GRANITE)),
        back: 9.0,
        bay_width: BAY_WIDTH,
        belts: &STAFF_BELTS,
        floor_rows,
        slope: Some(slope),
        ..FacadeSpec::default()
    }
}

/// Вогнутое крыло сбоку от арки с колоннами. Отступы: до первого окна и после последнего.
fn add_curved_wing(mesh: &mut MeshBuilder, curve: &[[f64; 2]], [start_margin, end_margin]: [f64; 2], slope: RoofSlope) {
    let length = curve.windows(2).map(|pair| length2(pair[1][0] - pair[0][0], pair[1][1] - pair[0][1])).fold(0.0, |sum, part| sum + part);
    let facade = build_facade(mesh, curve, &FacadeSpec { start_margin, end_margin, ..staff_style(&CURVED_FLOORS, slope) });
    let spans = round((length - start_margin - end_margin) / BAY_WIDTH);
    for i in (0..=spans as i32).map(f64::from) {
        facade.go(mesh, start_margin + ((length - start_margin - end_margin) * i) / spans);
        add_column(mesh, 0.0, 10.55, 1.3, 0.5, 9.85, ColumnStyle::plain(PLASTER_WHITE, 6));
        let entablature = WallSlab::new(0.0, 20.4, 1.2, 1.5, 0.8, 1.9, PLASTER_WHITE);
        add_wall_slab(mesh, entablature.showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
    }
}

/// Прямые фасады по краям
fn add_straight_facades(mesh: &mut MeshBuilder) {
    let slope = |ridge_y: f64, start: [f64; 2], end: [f64; 2]| RoofSlope { start: Some(start), end: Some(end), ..RoofSlope::new(ridge_y) };
    build_facade(mesh, &[[18.6, -123.6], [-28.0, -110.0]], &staff_style(&PLAIN_FLOORS, slope(20.8, [16.7, -132.4], [-28.4, -119.2])));
    for (wall, slope) in [
        ([[113.4, 24.6], [112.4, -52.6]], slope(19.95, [122.4, 20.1], [121.3, -53.4])),
        ([[173.6, 70.6], [113.4, 24.6]], slope(19.95, [173.5, 59.2], [122.4, 20.1])),
    ] {
        build_facade(mesh, &wall, &FacadeSpec { has_balustrade: true, ..staff_style(&PLAIN_FLOORS, slope) });
    }
}

/// Фасады на Дворцовую площадь
pub fn add_facades(mesh: &mut MeshBuilder) {
    add_curved_wing(mesh, &WEST_CURVE, [5.0, 1.0], RoofSlope { end: Some([16.7, -132.4]), ..RoofSlope::new(20.8) });
    add_curved_wing(mesh, &EAST_CURVE, [1.0, 5.0], RoofSlope { start: Some([121.3, -53.4]), ..RoofSlope::new(19.95) });
    add_straight_facades(mesh);
}
