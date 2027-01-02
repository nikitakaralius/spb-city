use shared::js::{cos, sin};

use super::colors::{BLACK_PLASTIC, CHROME, WHITE};
use super::mesh::{CockpitMesh, Part, Place, Skin};
use super::{GAUGES, INSTRUMENT_PANEL, INSTRUMENT_PANEL_TILT, Sign};

/// Большие шкалы круглее.
fn segments(radius: f64) -> u32 {
    if radius > 0.05 { 36 } else { 20 }
}

fn add_gauges(mesh: &mut CockpitMesh) {
    mesh.paint([0.02, 0.02, 0.022], Skin::Plastic);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.25, -0.085 + v * 0.175, -0.004], 2, 1);
    mesh.paint(WHITE, Skin::Picture);
    let signs = [Sign::Speedometer, Sign::Tachometer, Sign::FuelGauge, Sign::TemperatureGauge];
    for (sign, [x, y, radius]) in signs.into_iter().zip(GAUGES) {
        mesh.round_picture([x, y, 0.0], radius, sign, segments(radius));
    }
    for [gauge_x, gauge_y, gauge_radius] in GAUGES {
        mesh.paint(CHROME, Skin::Chrome);
        mesh.revolve_at(
            &[[gauge_radius + 0.007, 0.004], [gauge_radius + 0.004, 0.011], [gauge_radius + 0.001, 0.008]],
            segments(gauge_radius),
            [gauge_x, gauge_y, 0.0],
        );
        mesh.paint(BLACK_PLASTIC, Skin::Plastic);
        mesh.revolve_at(&[[gauge_radius + 0.001, 0.008], [gauge_radius, 0.0]], segments(gauge_radius), [gauge_x, gauge_y, 0.0]);
    }
}

fn add_warning_lamps(mesh: &mut CockpitMesh) {
    for [lamp_x, lamp_y, lamp_bit] in [[-0.212, 0.05, 1.0], [0.212, 0.05, 2.0], [-0.212, -0.03, 4.0], [0.212, -0.03, 8.0]] {
        mesh.paint([lamp_bit / 8.0, 0.0, 0.0], Skin::Lamp);
        mesh.lamp([lamp_x, lamp_y, 0.002], 0.008);
    }
}

/// стрелки скорости и оборотов: детали 2 и 3, их поворачивает шейдер
pub(super) fn add_moving_needles(mesh: &mut CockpitMesh) {
    mesh.paint([1.0, 0.16, 0.03], Skin::Needle);
    for needle in [Part::SpeedNeedle, Part::RevNeedle] {
        mesh.part = needle;
        mesh.block([0.0, 0.024, 0.006], [0.0016, 0.032, 0.0012], 0.001);
        mesh.paint(BLACK_PLASTIC, Skin::Plastic);
        mesh.revolve(&[[0.0, 0.011], [0.007, 0.01], [0.008, 0.003]], 12);
        mesh.paint([1.0, 0.16, 0.03], Skin::Needle);
    }
    mesh.part = Part::Body;
}

/// стрелки топлива и температуры стоят неподвижно
pub(super) fn add_fixed_needles(mesh: &mut CockpitMesh) {
    for ([gauge_x, gauge_y, _], needle_angle) in [(GAUGES[2], -0.35), (GAUGES[3], 0.25)] {
        mesh.paint([1.0, 0.16, 0.03], Skin::Needle);
        let sin_angle = sin(needle_angle);
        let cos_angle = cos(needle_angle);
        let quad = [[-0.0012, 0.0], [0.0012, 0.0], [0.0012, 0.019], [-0.0012, 0.019]].map(|[dx, dy]| {
            mesh.add_vertex(
                [gauge_x + dx * cos_angle + dy * sin_angle, gauge_y - 0.002 - dx * sin_angle + dy * cos_angle, 0.004],
                [0.0, 0.0, 1.0],
                [0.0; 2],
            )
        });
        mesh.add_quad(quad);
    }
}

/// щиток приборов: шкалы, лампочки, стрелки
pub(super) fn add_instrument_panel(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::at(INSTRUMENT_PANEL).pitch(-INSTRUMENT_PANEL_TILT));
    add_gauges(mesh);
    add_warning_lamps(mesh);
    mesh.place = None;
    add_moving_needles(mesh);
    mesh.place = Some(Place::at(INSTRUMENT_PANEL).pitch(-INSTRUMENT_PANEL_TILT));
    add_fixed_needles(mesh);
    mesh.place = None;
}
