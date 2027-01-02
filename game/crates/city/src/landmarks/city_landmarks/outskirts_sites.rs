use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::add_stroke_text;
use shared::city::{ConstructionSite, District, Lot};
use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js::{atan2, max, round, sin};
use shared::math::length2;

const BUILDING_LOT: u8 = 2;

const STATION_CONCRETE: Rgb = [172.0, 170.0, 164.0];

const STATION_FRAME_COLOR: Rgb = [52.0, 54.0, 58.0];

const STATION_WALL_COLOR: Rgb = [200.0, 186.0, 150.0];

const STATION_GLASS: Rgb = [44.0, 56.0, 68.0];

const SIGN_WHITE: Rgb = [232.0, 232.0, 228.0];

const MAST_GREY: Rgb = [120.0, 124.0, 128.0];

/// Вагон метро с окнами, дверями и крышей
fn add_metro_car(mesh: &mut MeshBuilder, x: f64, y: f64, heading: f64, has_end_windows: bool) {
    let car_blue = [30.0, 70.0, 150.0];
    let car_silver = [206.0, 212.0, 218.0];
    mesh.at(x, y, heading)
        .block(0.0, 1.0, 0.0, 19.2, 1.1, 2.7, 9.0, car_blue)
        .block(0.0, 2.1, 0.0, 19.2, 0.95, 2.68, 9.0, car_silver)
        .block(0.0, 3.05, 0.0, 19.2, 0.45, 2.7, 9.0, car_blue);
    for side in [1.0, -1.0] {
        mesh.face(
            [
                [-19.2 / 2.0, 3.5, side * 1.35],
                [19.2 / 2.0, 3.5, side * 1.35],
                [19.2 / 2.0, 3.9, side * 0.5],
                [-19.2 / 2.0, 3.9, side * 0.5],
            ],
            [0.0, 1.0, side],
            9.0,
            [130.0, 134.0, 138.0],
        );
        for door in (0..4).map(f64::from) {
            mesh.block((door - 1.5) * 4.7, 1.05, side * 1.36, 1.35, 2.25, 0.05, 9.0, [60.0, 104.0, 180.0]).block(
                (door - 1.5) * 4.7,
                2.15,
                side * 1.38,
                1.0,
                0.85,
                0.05,
                18.0,
                STATION_GLASS,
            );
        }
        for window_index in (0..3).map(f64::from) {
            mesh.block((window_index - 1.0) * 4.7, 2.15, side * 1.35, 2.6, 0.8, 0.05, 18.0, STATION_GLASS);
        }
    }
    mesh.face(
        [[-19.2 / 2.0, 3.9, -0.5], [19.2 / 2.0, 3.9, -0.5], [19.2 / 2.0, 3.9, 0.5], [-19.2 / 2.0, 3.9, 0.5]],
        [0.0, 1.0, 0.0],
        9.0,
        [130.0, 134.0, 138.0],
    );
    for end in [1.0, -1.0] {
        mesh.block(end * 6.4, 0.3, 0.0, 2.6, 0.7, 2.0, 9.0, [36.0, 38.0, 42.0]);
        if has_end_windows {
            mesh.block((end * 19.2) / 2.0, 2.1, 0.0, 0.06, 0.95, 2.2, 18.0, STATION_GLASS);
        }
    }
}

fn add_devyatkino_station(mesh: &mut MeshBuilder) {
    let place_station = |mesh: &mut MeshBuilder| {
        mesh.at(7034.0, 12317.0, 71.34);
    };
    place_station(mesh);
    mesh.block(85.0, 1.0, 15.0, 250.0, 6.6, 31.0, 15.0, STATION_WALL_COLOR)
        .block(85.0, 1.0, 15.0, 250.3, 0.9, 31.3, 15.0, [126.0, 122.0, 114.0])
        .block(85.0, 7.6, 15.0, 256.0, 1.5, 50.4, 15.0, STATION_CONCRETE)
        .block(85.0, 9.1, 15.0, 214.0, 1.7, 15.0, 15.0, [150.0, 150.0, 148.0]);
    for i in (0..14).map(f64::from) {
        mesh.block(-15.0 + i * 15.4, 10.8, 15.0, 7.0, 0.5, 9.0, 18.0, [70.0, 84.0, 96.0]);
    }
    for i in (0..=40).map(f64::from) {
        for z in [-5.6, 35.6] {
            mesh.block(-37.0 + i * 6.1, 7.05, z, 0.5, 0.6, 8.6, 15.0, [150.0, 148.0, 142.0]);
        }
    }
    for i in (0..=20).map(f64::from) {
        for z in [-7.6, 37.6] {
            mesh.block(-37.0 + i * 12.2, 1.0, z, 0.7, 6.2, 0.7, 15.0, STATION_CONCRETE);
        }
    }
    for i in 0..=20 {
        for side in [-1.0, 1.0] {
            let x = -37.0 + f64::from(i) * 12.2;
            let z = 15.0 + side * 15.6;
            if i % 5 == 2 {
                mesh.block(x, 1.0, z, 4.6, 2.7, 0.14, 18.0, STATION_GLASS)
                    .block(x, 3.8, z, 5.0, 0.4, 0.5, 15.0, STATION_FRAME_COLOR)
                    .block(x, 1.0, z + side * 0.05, 0.12, 2.7, 0.14, 15.0, STATION_FRAME_COLOR);
            } else {
                mesh.block(x, 3.1, z, 7.4, 2.3, 0.12, 18.0, STATION_GLASS).block(x, 2.9, z, 7.7, 0.16, 0.3, 15.0, STATION_CONCRETE);
            }
        }
    }
    for side in [-1.0, 1.0] {
        mesh.block(85.0, 0.0, 15.0 + side * 20.6, 250.0, 1.12, 9.4, 15.0, [146.0, 144.0, 138.0])
            .block(85.0, 1.12, 15.0 + side * 24.7, 250.0, 0.02, 0.35, 15.0, [226.0, 196.0, 60.0])
            .block(85.0, 7.7, 15.0 + side * 25.3, 30.0, 2.2, 0.3, 15.0, [24.0, 46.0, 104.0]);
        for x in [-10.0, 180.0] {
            mesh.block(x, 7.7, 15.0 + side * 25.3, 22.0, 1.8, 0.3, 15.0, [24.0, 46.0, 104.0]);
        }
        for i in (0..9).map(f64::from) {
            mesh.block(-20.0 + i * 25.0, 1.12, 15.0 + side * 18.6, 2.2, 0.45, 0.5, 15.0, [96.0, 66.0, 42.0]);
        }
        add_stroke_text(mesh, "ДЕВЯТКИНО", 85.0, 8.0, 15.0 + side * 25.55, 1.7, 2.6, 0.13, 19.0, [236.0, 232.0, 220.0], side);
        for x in [-10.0, 180.0] {
            add_stroke_text(mesh, "ДЕВЯТКИНО", x, 8.05, 15.0 + side * 25.55, 1.2, 1.9, 0.09, 19.0, [236.0, 232.0, 220.0], side);
        }
    }
    for side in [-1.0, 1.0] {
        let end_x = 85.0 + side * 125.0;
        mesh.block(end_x + side * 0.2, 1.0, 15.0, 0.2, 3.2, 24.0, 18.0, STATION_GLASS).block(
            end_x + side * 2.2,
            4.4,
            15.0,
            4.4,
            0.35,
            26.0,
            15.0,
            STATION_FRAME_COLOR,
        );
        for i in (0..=8).map(f64::from) {
            mesh.block(end_x + side * 0.35, 1.0, 3.0 + i * 3.0, 0.16, 3.2, 0.16, 15.0, STATION_FRAME_COLOR);
        }
        for step in (0..4).map(f64::from) {
            mesh.block(
                end_x + side * (4.6 - step * 0.4),
                0.0,
                15.0,
                1.2 + 0.8 * step,
                0.25 * (step + 1.0),
                26.0,
                2.0,
                [150.0, 146.0, 140.0],
            );
        }
        let sign_spot = mesh.to_scene(end_x + side * 0.5, 15.0);
        mesh.at(sign_spot[0], -sign_spot[1], 71.34 + (if side > 0.0 { 90.0 } else { -90.0 }));
        add_stroke_text(mesh, "ДЕВЯТКИНО", 2.0, 5.2, 0.0, 1.7, 1.65, 0.12, 19.0, [236.0, 232.0, 220.0], 1.0);
        add_stroke_text(mesh, "М", -8.4, 5.1, 0.0, 2.0, 1.5, 0.17, 19.0, [60.0, 120.0, 255.0], 1.0);
        place_station(mesh);
    }
    mesh.solid(85.0, 15.0, 250.0, 50.0);
    for i in (-1..6).map(f64::from) {
        let x = i * 48.0;
        for z in [-19.4, 55.0] {
            mesh.block(x, 0.0, z, 0.35, 8.8, 0.35, 15.0, MAST_GREY);
        }
        mesh.block(x, 8.3, -16.0, 0.16, 0.16, 7.0, 15.0, MAST_GREY).block(x, 8.3, 49.5, 0.16, 0.16, 11.4, 15.0, MAST_GREY);
    }
}

/// Недостроенный дом: низ уже облицован, выше каркас и арматура.
fn add_construction_site(mesh: &mut MeshBuilder, site: &ConstructionSite, site_index: usize) {
    let [house_length, floors] = site.numbers.map(|number| number as f64);
    let site_random = |salt: f64| {
        let noise = sin(site_index as f64 * 12.9898 + salt * 78.233) * 43758.5453;
        noise - noise.floor()
    };
    let clad_floors = (floors * site_random(2.0) * 0.7).floor();
    let house_depth = 15.0;
    let bays = round(house_length / 6.2);
    let wall_color = [[150.0, 96.0, 76.0], [196.0, 190.0, 176.0], [178.0, 176.0, 170.0], [186.0, 166.0, 128.0]][site_index % 4];
    let concrete_color = [150.0, 148.0, 142.0];
    mesh.at(site.x, site.y, (site.angle * 180.0) / PI);
    for floor in (0..=floors as i32).map(f64::from) {
        let floor_y = floor * 3.05;
        mesh.block(0.0, floor_y, 0.0, house_length, 0.24, house_depth, 9.0, concrete_color);
        if floor == floors {
            break;
        }
        if floor < clad_floors {
            mesh.block(0.0, floor_y + 0.24, 0.0, house_length - 0.5, 2.81, house_depth - 0.5, 9.0, wall_color);
        } else {
            for column in (0..=bays as i32).map(f64::from) {
                for z in [-house_depth / 2.0 + 0.5, 0.0, house_depth / 2.0 - 0.5] {
                    mesh.block((column / bays - 0.5) * (house_length - 1.0), floor_y + 0.24, z, 0.45, 2.81, 0.45, 9.0, concrete_color);
                }
            }
        }
        if floor < clad_floors {
            for window_index in (0..bays as i32).map(f64::from) {
                for side in [1.0, -1.0] {
                    mesh.block(
                        (window_index + 0.5 - bays / 2.0) * (house_length / bays),
                        floor_y + 1.0,
                        side * (house_depth / 2.0 - 0.22),
                        1.7,
                        1.5,
                        0.1,
                        18.0,
                        [26.0, 30.0, 34.0],
                    );
                }
            }
        }
    }
    for core_offset in [-0.28, 0.28] {
        mesh.block(house_length * core_offset, 0.0, 0.0, 5.0, floors * 3.05 + 3.4, 6.0, 9.0, [162.0, 160.0, 154.0]);
    }
    for i in 0..=(bays * 2.0) as i32 {
        if site_random(9.0 + f64::from(i)) > 0.35 {
            mesh.bar(
                [(f64::from(i) / bays / 2.0 - 0.5) * (house_length - 1.0), floors * 3.05, ((f64::from(i % 3)) - 1.0) * 6.0],
                [(f64::from(i) / bays / 2.0 - 0.5) * (house_length - 1.0), floors * 3.05 + 1.3, ((f64::from(i % 3)) - 1.0) * 6.0],
                0.05,
                23.0,
                [120.0, 70.0, 50.0],
            );
        }
    }
    mesh.block(
        house_length / 2.0 + 1.0,
        0.0,
        -house_depth / 2.0 - 6.0,
        6.0,
        2.6,
        2.4,
        9.0,
        [[70.0, 110.0, 170.0], [210.0, 210.0, 204.0], [190.0, 120.0, 50.0]][site_index % 3],
    )
    .block(house_length / 2.0 + 1.0, 2.6, -house_depth / 2.0 - 6.0, 6.0, 2.6, 2.4, 9.0, [210.0, 210.0, 204.0]);
    mesh.block(-house_length / 2.0 + 6.0, 0.0, -house_depth / 2.0 - 6.0, 5.0, 1.1, 1.2, 9.0, [188.0, 176.0, 150.0]).solid(
        0.0,
        0.0,
        house_length,
        house_depth,
    );
}

/// Забор вокруг двора, где идёт стройка, с проёмом для ворот.
fn add_fence(mesh: &mut MeshBuilder, lot: &Lot, lot_index: usize) {
    let ring = &lot.outline;
    let fence_color = [[44.0, 92.0, 150.0], [96.0, 120.0, 104.0], [196.0, 198.0, 196.0]][lot_index % 3];
    for (i, from) in ring.iter().enumerate() {
        let to = ring[(i + 1) % ring.len()];
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let side_length = length2(dx, dy);
        if side_length < 6.0 {
            continue;
        }
        let panels = max(1.0, round(side_length / 40.0));
        for k in 0..panels as usize {
            if panels > 1.0 && k == lot_index % panels as usize && i == 0 {
                continue;
            }
            let t = (k as f64 + 0.5) / panels;
            mesh.at(from[0] + dx * t, from[1] + dy * t, (atan2(dy, dx) * 180.0) / PI).block(
                0.0,
                0.0,
                0.0,
                side_length / panels - 0.1,
                2.2,
                0.08,
                9.0,
                fence_color,
            );
        }
    }
}

fn add_mega_signs(mesh: &mut MeshBuilder) {
    for [sign_x, sign_y, sign_heading] in [[10880.0, -4972.0, 154.0], [11236.0, -4778.0, 26.0], [10823.0, -5215.0, -97.0]] {
        mesh.at(sign_x, sign_y, sign_heading);
        add_stroke_text(mesh, "МЕГА", 0.0, 13.6, 0.0, 6.0, 6.2, 0.45, 19.0, [238.0, 238.0, 232.0], 1.0);
        mesh.block(0.0, 13.0, -0.6, 27.0, 0.3, 0.3, 23.0, STATION_FRAME_COLOR);
    }
    {
        mesh.at(10770.0, -4962.0, 40.0)
            .block(0.0, 0.0, 0.0, 3.4, 26.0, 1.2, 15.0, [228.0, 228.0, 224.0])
            .block(0.0, 17.0, 0.0, 7.6, 8.0, 1.5, 15.0, [190.0, 30.0, 44.0])
            .solid(0.0, 0.0, 4.0, 2.0);
        for face in [1.0, -1.0] {
            add_stroke_text(mesh, "МЕГА", 0.0, 19.4, face * 0.85, 2.8, 1.72, 0.17, 19.0, SIGN_WHITE, face);
        }
    }
}

fn add_phone_booths(mesh: &mut MeshBuilder) {
    for [booth_x, booth_y, booth_heading] in [[11236.0, -4012.0, 0.0], [11238.4, -4012.0, 0.0], [11330.0, -4012.0, 0.0]] {
        mesh.at(booth_x, booth_y, booth_heading)
            .block(0.0, 0.0, 0.0, 0.95, 0.2, 0.95, 15.0, [120.0, 16.0, 20.0])
            .block(0.0, 2.25, 0.0, 0.98, 0.35, 0.98, 15.0, [170.0, 20.0, 26.0])
            .dome(0.0, 2.6, 0.0, 0.5, 0.18, 15.0, [170.0, 20.0, 26.0], LatheOptions::segments(12));
        for corner_x in [-1.0, 1.0] {
            for corner_z in [-1.0, 1.0] {
                mesh.block(corner_x * 0.42, 0.2, corner_z * 0.42, 0.12, 2.05, 0.12, 15.0, [170.0, 20.0, 26.0]);
            }
        }
        mesh.block(0.0, 0.35, 0.0, 0.8, 1.9, 0.8, 18.0, [90.0, 104.0, 112.0]);
        for i in (1..6).map(f64::from) {
            mesh.block(0.0, 0.2 + i * 0.34, 0.0, 0.86, 0.04, 0.86, 15.0, [170.0, 20.0, 26.0]);
        }
        mesh.solid(0.0, 0.0, 1.0, 1.0);
    }
}

/// Станция Девяткино, стройки, вывески МЕГА и красные будки
pub fn add_outskirts_sites(mesh: &mut MeshBuilder, district: &District) {
    add_devyatkino_station(mesh);
    for car in &district.metro_cars {
        add_metro_car(mesh, car.x, car.y, (car.angle * 180.0) / PI, true);
    }
    for (index, site) in district.construction_sites.iter().enumerate().filter(|(_, site)| site.numbers[1] != 0) {
        add_construction_site(mesh, site, index);
    }
    for (index, lot) in district.lots.iter().enumerate().filter(|(_, lot)| lot.kind == BUILDING_LOT) {
        let is_under_construction = district
            .construction_sites
            .iter()
            .any(|site| site.numbers[1] != 0 && length2(site.x - lot.x, site.y - lot.y) < max(lot.length, lot.width));
        if is_under_construction {
            add_fence(mesh, lot, index);
        }
    }
    add_mega_signs(mesh);
    add_phone_booths(mesh);
}
