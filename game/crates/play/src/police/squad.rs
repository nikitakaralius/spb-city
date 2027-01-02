//! Фигуры полицейских: форма, табличка на спине и пистолет в руке.

use canvas::{Studio, TextAlign};
use shared::geometry::PropMesh;
use shared::js::{cos, sin};
use shared::math::Vec3;
use world::people::body::outfit::{Fingers, Hat, Shoe};
use world::people::looks::PersonLook;
use world::people::stage::mesh::Panel;
use world::people::stage::screen::Picture;
use world::people::stage::{Placement, Stage, Standing};

use super::patrol::Cop;

/// Сколько полицейских у одного игрока.
pub const SLOTS: usize = 8;
/// Сколько видно чужих полицейских.
pub const FOREIGN_SLOTS: usize = 16;
/// От руки до конца ствола.
pub const BARREL: f64 = 0.24;
/// Ствол выше кисти на столько.
pub const ABOVE_HAND: f64 = 0.05;

const NAVY: PersonLook = PersonLook {
    top: Some(0x1b2743),
    pants: Some(0x141a2b),
    belt: Some(0x0b0c0f),
    hat: Some(Hat::Police),
    hat_color: Some(0x1a2440),
    shoes: Some(0x0c0d10),
    shoe: Some(Shoe::Boot),
    vest: Some(0xb6cc00),
    stripe: Some(0xe4e8ec),
    right_hand: Some(Fingers::Fist),
    ..PersonLook::PLAIN
};

const LOOKS: [PersonLook; 5] = [
    PersonLook { height: Some(1.82), fat: 0.35, ..NAVY },
    PersonLook { height: Some(1.72), skin: Some(0xe0b592), ..NAVY },
    PersonLook { height: Some(1.77), hair: Some(0x6a4a2a), ..NAVY },
    PersonLook { height: Some(1.69), is_female: true, hair: Some(0x7a5530), ..NAVY },
    PersonLook { height: Some(1.88), ..NAVY },
];

const BLACK: [f64; 4] = [0.016, 0.016, 0.019, 0.1];
const PICTURE: [u32; 2] = [1024, 128];
const LABEL: [u32; 2] = [256, 64];

fn pistol() -> PropMesh {
    let mut mesh = PropMesh::default();
    mesh.block([0.0, -0.115, 0.045], [0.03, 0.2, 0.034], BLACK);
    mesh.block([0.0, -0.012, 0.0], [0.028, 0.045, 0.11], BLACK);
    mesh
}

/// Площадка с полицейскими, пока все под землёй.
pub fn build_squad(slots: usize) -> Stage {
    let mut stage = Stage::default();
    let pistol = pistol();
    let [right, bottom] = [f64::from(LABEL[0]) / f64::from(PICTURE[0]), f64::from(LABEL[1]) / f64::from(PICTURE[1])];
    for (number, look) in LOOKS.iter().cycle().take(slots).enumerate() {
        let slot = stage.add_person(&PersonLook { number: number as f64, ..*look }, true);
        let back = -0.16 - if look.fat > 0.0 { 0.03 } else { 0.0 };
        let placement = Placement { place: [0.0, 1.27, back], heading: 180.0, ..Placement::default() };
        stage.add_to_chest(slot, &Panel { placement, width: 0.26, height: 0.065, picture: [0.0, 0.0, right, bottom] });
        stage.add_to_hand(slot, &pistol);
    }
    stage
}

/// Надпись на спине.
pub fn draw_label(studio: &Studio) -> Picture {
    let [width, height] = LABEL;
    let mut label = studio.canvas(width, height);
    label.set_fill_style("#10182e");
    label.set_font("800 46px Arial");
    label.set_text_align(TextAlign::Center);
    label.fill_text_within("ПОЛИЦИЯ", f64::from(width) / 2.0, 48.0, f64::from(width) - 8.0);
    let drawn = label.get_image_data(0, 0, width, height);
    let [full_width, full_height] = PICTURE;
    let mut rgba = vec![0; (full_width * full_height * 4) as usize];
    for (row, line) in rgba.chunks_exact_mut(full_width as usize * 4).zip(drawn.data.chunks_exact(width as usize * 4)) {
        row[..line.len()].copy_from_slice(line);
    }
    Picture { width: full_width, height: full_height, rgba }
}

/// Ставит фигуру полицейского в город.
pub fn show_cop(stage: &mut Stage, cop: &Cop) {
    let &Cop { slot, x, y, yaw, height, .. } = cop;
    stage.show(slot, Standing { x, y, yaw, height }, &cop.pose());
}

/// Дуло в руке полицейского, в осях сцены.
pub fn muzzle(stage: &Stage, slot: usize, yaw: f64) -> Vec3 {
    let [x, y, height] = stage.right_hand(slot);
    Vec3::new(x + sin(yaw) * BARREL, height + ABOVE_HAND, -y - cos(yaw) * BARREL)
}
