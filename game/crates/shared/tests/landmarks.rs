//! Сверка статуй и мелких памятников со старой игрой бит в бит. Отпечатки снимает `node game/tools/landmarks-reference.ts`,
//! порядок случайных чисел там такой же.
#![cfg(target_arch = "aarch64")]

mod map_kit;

use shared::digest::{Dice, Digest};
use shared::geometry::{LatticePanel, Mesh, MeshBuilder, MeshSettings, Rgb};
use shared::js::{cos, round, sin};
use shared::landmarks::statues::*;
use shared::landmarks::{
    Clearing, LandmarkTops, STRELNA_YARD, TopsCollector, elagin_palace, embankment_park, extrude_outline, southern_details,
};

fn assert_print(name: &str, run: impl FnOnce(&mut Digest)) {
    map_kit::assert_print(include_str!("landmarks.json"), name, run);
}

fn settings(near: [f64; 3]) -> [MeshSettings; 3] {
    let plain = MeshSettings { near: None, far_detail: None, vertex_limit: None };
    [plain, MeshSettings { far_detail: Some(1.0), ..plain }, MeshSettings { near: Some(near), far_detail: Some(3.0), ..plain }]
}

fn digest_mesh(digest: &mut Digest, mesh: &Mesh) {
    digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
    if let Some(far) = &mesh.far_indices {
        digest.numbers(far);
    }
}

struct Cast {
    spot: [f64; 3],
    scale: f64,
    turn: f64,
    material: f64,
    color: Rgb,
}

fn check(name: &str, seed: u32, draw: impl Fn(&mut MeshBuilder, Cast, &mut Dice)) {
    assert_print(name, |digest| {
        for settings in settings([0.0, 0.0, 600.0]) {
            let mut dice = Dice::new(seed);
            let mut mesh = MeshBuilder::with_settings(settings);
            for _ in 0..60 {
                let [x, y] = [0; 2].map(|_| dice.between(-500.0, 500.0));
                mesh.at(x, y, dice.between(-360.0, 360.0));
                let spot = [[-20.0, 20.0], [0.0, 24.0], [-20.0, 20.0]].map(|[low, high]| dice.between(low, high));
                let scale = dice.between(0.3, 3.0);
                let turn = dice.between(-4.0, 4.0);
                let material = [23.0, 15.0, 34.0, 16.0, 35.0][dice.below(5) as usize];
                let color = [0; 3].map(|_| f64::from(dice.below(256)));
                draw(&mut mesh, Cast { spot, scale, turn, material, color }, &mut dice);
            }
            digest_mesh(digest, &mesh.finish().parts[0]);
        }
    });
}

fn flag(dice: &mut Dice) -> bool {
    dice.below(2) == 1
}

fn maybe_flag(dice: &mut Dice) -> Option<bool> {
    [None, Some(false), Some(true)][dice.below(3) as usize]
}

fn arm(dice: &mut Dice) -> ArmPose {
    [ArmPose::Down, ArmPose::Forward, ArmPose::Up][dice.below(3) as usize]
}

#[test]
fn statue_any_options_matches_old_game() {
    check("statue", 701, |mesh, Cast { spot, scale, turn, material, color }, dice| {
        let options = FigureOptions {
            is_low_detail: maybe_flag(dice),
            right_arm: arm(dice),
            left_arm: arm(dice),
            has_beard: flag(dice),
            has_wreath: flag(dice),
            has_wings: flag(dice),
            has_cloak: flag(dice),
            has_loincloth: flag(dice),
            has_robe: flag(dice),
            is_nude: maybe_flag(dice),
            is_seated: flag(dice),
            is_striding: flag(dice),
            is_atlant: dice.below(5) == 0,
        };
        add_statue(mesh, spot, scale, turn, material, color, options);
    });
}

#[test]
fn horse_any_options_matches_old_game() {
    check("horse", 702, |mesh, Cast { spot, scale, material, color, .. }, dice| {
        let options = HorseOptions {
            rear_angle: if flag(dice) { dice.between(-0.3, 0.9) } else { 0.0 },
            is_low_detail: maybe_flag(dice),
            is_walking: flag(dice),
            has_saddle: flag(dice),
            without_bridle: !flag(dice),
            reins: flag(dice).then(|| [[-0.2, 0.6], [1.6, 2.4], [-0.2, 0.2]].map(|[low, high]| dice.between(low, high))),
        };
        add_horse(mesh, spot, scale, material, color, options);
    });
}

#[test]
fn lion_any_pose_matches_old_game() {
    check("lion", 703, |mesh, Cast { spot, scale, turn, material, color }, dice| {
        let options = LionOptions {
            pose: [LionPose::Sitting, LionPose::Lying, LionPose::Standing][dice.below(3) as usize],
            has_paw_on_ball: flag(dice),
            has_gilt_wings: flag(dice),
        };
        add_lion(mesh, spot, scale, turn, material, color, options);
    });
}

#[test]
fn sphinx_and_bust_match_old_game() {
    check("sphinx", 704, |mesh, Cast { spot, scale, turn, material, color }, _| {
        add_sphinx(mesh, spot, scale, turn, material, color);
    });
    check("bust", 705, |mesh, Cast { spot, scale, turn, material, color }, dice| {
        let options = BustOptions { has_beard: flag(dice), has_wreath: flag(dice) };
        add_bust(mesh, spot, scale, turn, material, color, options);
    });
}

#[test]
fn roof_figures_match_old_game() {
    check("roofFigure", 706, |mesh, Cast { spot, scale, material, color, .. }, dice| {
        let figure =
            RoofFigure { variant: dice.below(4), is_low_detail: maybe_flag(dice), has_wings: flag(dice), is_arm_raised: flag(dice) };
        add_roof_figure(mesh, spot, scale, material, color, figure);
    });
    check("glory", 707, |mesh, Cast { spot, scale, material, color, .. }, dice| {
        add_winged_glory(mesh, spot, scale, if flag(dice) { 1.0 } else { -1.0 }, material, color);
    });
    check("eagle", 708, |mesh, Cast { spot, scale, material, color, .. }, _| {
        add_double_eagle(mesh, spot, scale, material, color);
    });
}

#[test]
fn columns_match_old_game() {
    check("column", 709, |mesh, Cast { spot, scale, material, color, .. }, dice| {
        let height = dice.between(5.0, 20.0);
        let options = ColumnShaft {
            is_fluted: flag(dice),
            capital_height: flag(dice).then(|| dice.between(0.5, 2.0)),
            base: flag(dice).then_some((2.0, [100.0, 90.0, 80.0])),
            capital: flag(dice).then_some((11.0, [226.0, 168.0, 62.0])),
        };
        add_column_shaft(mesh, spot, scale * 0.4, height, material, color, options);
    });
    check("capital", 710, |mesh, Cast { spot: [x, y, z], scale, material, color, .. }, dice| {
        add_capital(mesh, [x, y * 3.0, z], scale * 0.4, scale, material, color, flag(dice));
    });
}

#[test]
fn extruded_outline_matches_old_game() {
    check("outline", 711, |mesh, Cast { scale, material, color, .. }, dice| {
        let count = 3 + dice.below(8);
        let angle = |i: u32| (f64::from(i) / f64::from(count)) * 6.0;
        let outline: Vec<[f64; 2]> = (0..count).map(|i| [cos(angle(i)) * scale, sin(angle(i)) * scale]).collect();
        let back = dice.between(-1.0, 1.0);
        let front = back + dice.between(0.1, 1.0);
        extrude_outline(mesh, &outline, [back, front], material, color);
    });
}

/// Решётка из сборщика деталей: плоский прямоугольник с двух сторон, рисунок в прозрачности.
fn draw_lattice(mesh: &mut MeshBuilder, panel: LatticePanel) {
    let LatticePanel { left_x, right_x, base_y, z, height, pattern, color } = panel;
    let code = f64::from(pattern) * 64.0 + round(height * 20.0);
    for (side, from, to) in [(1.0, left_x, right_x), (-1.0, right_x, left_x)] {
        let corners = [(from, 0.0), (to, 0.0), (to, height), (from, height)]
            .map(|(x, y)| mesh.add_vertex_with_alpha([x, base_y + y, z], [0.0, 0.0, side], 10.0, color, [x - left_x, y], code));
        mesh.add_quad(corners);
    }
}

fn build_details(settings_of: impl Fn([f64; 3]) -> MeshSettings) -> Vec<Mesh> {
    let build = |detail: &shared::landmarks::LocalDetail| {
        let mut mesh = MeshBuilder::with_settings(settings_of([detail.x, detail.y, 600.0]));
        mesh.lattice_panel = Some(draw_lattice);
        (detail.build)(&mut mesh, [detail.x, detail.y]);
        mesh.finish().parts.remove(0)
    };
    elagin_palace::details().iter().map(build).collect()
}

#[test]
fn elagin_island_details_match_old_game() {
    let built: [Vec<Mesh>; 3] = std::array::from_fn(|i| build_details(|near| settings(near)[i]));
    for index in 0..built[0].len() {
        let name = match index {
            0 => "palace".to_owned(),
            1 => "spit".to_owned(),
            _ => format!("feeder{}", index - 2),
        };
        assert_print(&name, |digest| built.iter().for_each(|meshes| digest_mesh(digest, &meshes[index])));
    }
}

#[test]
fn landmark_tops_match_old_game() {
    let meshes = build_details(|near| settings(near)[0]);
    assert_print("tops", |digest| {
        let mut all = LandmarkTops::default();
        for mesh in &meshes {
            let mut collector = TopsCollector::default();
            collector.add(mesh);
            let patch = collector.finish();
            all.add(&patch);
            for &([column, row], height) in &patch.cells {
                digest.numbers(&[f64::from(column), f64::from(row), f64::from(height)]);
            }
        }
        let steps = |low: f64, high: f64| std::iter::successors(Some(low), |v| Some(v + 2.7)).take_while(move |v| *v < high);
        for x in steps(-2600.0, -2500.0) {
            for y in steps(4440.0, 4540.0) {
                digest.number(all.at(x, y).unwrap_or(-1.0));
            }
        }
    });
}

#[test]
fn places_around_landmarks_match_old_game() {
    assert_print("places", |digest| {
        for detail in elagin_palace::details() {
            digest.numbers(&[&[detail.x, detail.y, detail.radius], detail.visible_from.as_slice()].concat());
        }
        for Clearing { x, y, radius, wire_radius } in elagin_palace::clearings().into_iter().chain(southern_details::clearings()) {
            digest.numbers(&[x, y, radius, wire_radius.unwrap_or_default()]);
        }
        digest.numbers(elagin_palace::spit_paved_area().as_flattened());
        digest.numbers(STRELNA_YARD.as_flattened());
        for outline in embankment_park::paved_areas().iter().chain(&embankment_park::chain_lines()) {
            digest.numbers(outline.as_flattened());
        }
        for light in southern_details::mast_warning_lights() {
            digest.numbers(&light);
        }
        for pole in [southern_details::heavy_poles(), southern_details::light_poles()].concat() {
            digest.numbers(&[pole.x, pole.y, pole.angle]);
        }
    });
}
