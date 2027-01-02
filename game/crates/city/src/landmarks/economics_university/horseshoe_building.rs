use std::f64::consts::PI;

use crate::landmarks::facade_kit::{FacadeBelt, FacadeSpec, FloorRow, WindowStyle, add_window, build_facade};
use shared::geometry::MeshBuilder;
use shared::js;

use crate::landmarks::economics_university::bank_kit::{
    BANK_PLINTH, BANK_ROOF, BANK_WHITE, BANK_YELLOW, RAILING_INNER_ARC, RAILING_OUTER_ARC,
};
use crate::landmarks::economics_university::campus::{add_rustication, place_campus, to_world_path, use_campus_frame};

const WING_FLOORS: [FloorRow; 3] = [FloorRow::new(1.6, 1.3, 1.9), FloorRow::new(4.7, 3.0, 1.5).arched(1.5), FloorRow::new(8.2, 1.25, 1.7)];
const WING_BELTS: [FacadeBelt; 3] = [FacadeBelt::new(7.2, 0.4, 0.28), FacadeBelt::new(10.4, 0.25, 0.12), FacadeBelt::new(11.05, 0.55, 0.6)];

fn wing_style() -> FacadeSpec<'static> {
    FacadeSpec {
        wall_height: 11.6,
        wall_color: BANK_YELLOW,
        bay_width: 5.4,
        window_segments: 6,
        plinth: Some((0.9, BANK_PLINTH)),
        floor_rows: &WING_FLOORS,
        belts: &WING_BELTS,
        ..FacadeSpec::default()
    }
}

const SIDE_WING_FLOORS: [FloorRow; 3] =
    [FloorRow::new(1.4, 1.5, 2.5), FloorRow::new(4.9, 2.4, 1.2).arched(1.2), FloorRow::new(8.2, 1.25, 1.7)];

fn side_wing_style() -> FacadeSpec<'static> {
    FacadeSpec { bay_width: 5.8, floor_rows: &SIDE_WING_FLOORS, ..wing_style() }
}

/// Фасады подковы: снаружи, по торцам и со двора
fn add_horseshoe_facades(mesh: &mut MeshBuilder) {
    for court_path in [
        [&[[92.8, 1.0]][..], &RAILING_OUTER_ARC[0..8], &[[19.5, -149.9]][..]].concat(),
        [&[[-17.5, -149.85]][..], &RAILING_OUTER_ARC[11..], &[[-91.3, -10.3], [-91.5, 0.8]][..]].concat(),
    ] {
        let court_facade = build_facade(mesh, &to_world_path(&court_path), &wing_style());
        add_rustication(mesh, &court_facade, 0.4, 1.4, 7.0, 0.62);
    }
    build_facade(mesh, &to_world_path(&[[61.6, -53.4], [61.0, 0.8]]), &side_wing_style());
    build_facade(mesh, &to_world_path(&[[-59.9, 0.9], [-60.0, -53.7]]), &side_wing_style());
    build_facade(
        mesh,
        &to_world_path(
            &[
                &[[-21.8, -65.1], [-21.6, -70.2]][..],
                &RAILING_INNER_ARC[..],
                &[[54.0, -61.4], [54.1, -69.0], [26.2, -69.8], [26.3, -65.5]][..],
            ]
            .concat(),
        ),
        &side_wing_style(),
    );
}

/// Расстояние от центра подковы до стены по лучу под этим углом
fn cast_ray_to_wall(wall_path: &[[f64; 2]], angle: f64) -> f64 {
    let apse_center = [1.05, -61.8];
    let ray_x = js::cos(angle);
    let ray_z = -js::sin(angle);
    for i in 0..wall_path.len() - 1 {
        let segment_start = wall_path[i];
        let segment_delta = [wall_path[i + 1][0] - segment_start[0], wall_path[i + 1][1] - segment_start[1]];
        let cross = ray_x * segment_delta[1] - ray_z * segment_delta[0];
        let offset_x = segment_start[0] - apse_center[0];
        let offset_z = segment_start[1] - apse_center[1];
        let distance = (offset_x * segment_delta[1] - offset_z * segment_delta[0]) / cross;
        let segment_share = (offset_x * ray_z - offset_z * ray_x) / cross;
        if distance > 0.0 && (-0.001..=1.001).contains(&segment_share) {
            return distance;
        }
    }
    0.0
}

/// Сечения крыши по дуге: наружный и внутренний край
fn horseshoe_roof_sections() -> Vec<[f64; 4]> {
    let mut roof_sections = vec![[93.6, 0.9, 60.3, 0.9], [93.7, -61.8, 60.3, -61.8]];
    for i in 1..24 {
        let angle = i as f64 / 24.0 * PI;
        let outer_radius = cast_ray_to_wall(&RAILING_OUTER_ARC, angle) + 1.0;
        let inner_radius = cast_ray_to_wall(&RAILING_INNER_ARC, angle) - 1.0;
        if inner_radius > 0.0 {
            roof_sections.push([
                1.05 + js::cos(angle) * outer_radius,
                -61.8 - js::sin(angle) * outer_radius,
                1.05 + js::cos(angle) * inner_radius,
                -61.8 - js::sin(angle) * inner_radius,
            ]);
        }
    }
    roof_sections.extend([[-91.7, -61.8, -59.2, -61.8], [-92.1, 0.9, -59.2, 0.9]]);
    roof_sections
}

/// Крыша подковы с трубами
fn add_horseshoe_roof(mesh: &mut MeshBuilder) {
    let roof_sections = horseshoe_roof_sections();
    use_campus_frame(mesh, 0.0);
    for i in 0..roof_sections.len() - 1 {
        let section = roof_sections[i];
        let next_section = roof_sections[i + 1];
        let ridge_point = |eaves: [f64; 4]| [(eaves[0] + eaves[2]) / 2.0, 16.6, (eaves[1] + eaves[3]) / 2.0];
        mesh.face(
            [[section[0], 11.6, section[1]], [next_section[0], 11.6, next_section[1]], ridge_point(next_section), ridge_point(section)],
            [0.0, 1.0, 0.0],
            3.0,
            BANK_ROOF,
        )
        .face(
            [[section[2], 11.6, section[3]], [next_section[2], 11.6, next_section[3]], ridge_point(next_section), ridge_point(section)],
            [0.0, 1.0, 0.0],
            3.0,
            BANK_ROOF,
        );
        if i % 3 == 1 {
            let ridge = ridge_point(section);
            mesh.block(ridge[0] * 0.94, 14.6, ridge[2] + (if ridge[2] < -62.0 { 3.0 } else { 0.0 }), 1.7, 3.6, 1.1, 15.0, BANK_YELLOW)
                .block(ridge[0] * 0.94, 18.2, ridge[2] + (if ridge[2] < -62.0 { 3.0 } else { 0.0 }), 1.95, 0.2, 1.35, 15.0, BANK_WHITE);
        }
    }
}

/// Корпус подковой с пристройкой у ворот
pub fn add_horseshoe_building(mesh: &mut MeshBuilder) {
    add_horseshoe_facades(mesh);
    add_horseshoe_roof(mesh);
    place_campus(mesh, -94.2, -5.3, 0.0)
        .block(0.0, 0.0, 0.0, 5.4, 5.6, 9.8, 15.0, BANK_YELLOW)
        .block(0.0, 5.6, 0.0, 6.0, 0.35, 10.4, 15.0, BANK_WHITE);
    add_window(mesh, 0.0, 1.4, 1.3, 2.0, 4.9, WindowStyle::default());
}
