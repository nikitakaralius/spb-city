use crate::landmarks::city_landmarks::sign_text::add_sign_text;
use shared::geometry::MeshBuilder;

/// Надпись «Город-герой Ленинград» на крыше у площади Восстания
pub fn add_gorod_geroy_sign(mesh: &mut MeshBuilder) {
    mesh.at(2606.8, -848.6, -35.7);
    let slogan = "ГОРОД-ГЕРОЙ ЛЕНИНГРАД";
    let letter_step = 2.75;
    let slogan_width = slogan.chars().count() as f64 * letter_step;
    let slogan_y = 26.7;
    add_sign_text(mesh, slogan, slogan_y, 0.0, 3.3, letter_step, 0.25, 19.0, [232.0, 228.0, 214.0]);
    let mut x = -slogan_width / 2.0;
    while x < slogan_width / 2.0 {
        mesh.bar([x, slogan_y - 4.0, -0.3], [x, slogan_y + 3.4, -0.3], 0.06, 23.0, [70.0, 72.0, 74.0]).bar(
            [x, slogan_y + 2.6, -0.3],
            [x, slogan_y - 2.5, -3.4],
            0.05,
            23.0,
            [70.0, 72.0, 74.0],
        );
        x += 5.5;
    }
    for rail in [-0.7, 1.6] {
        mesh.bar([-slogan_width / 2.0, slogan_y + rail, -0.3], [slogan_width / 2.0, slogan_y + rail, -0.3], 0.05, 23.0, [70.0, 72.0, 74.0]);
    }
    mesh.bar([-0.35, slogan_y + 1.6, -0.3], [-0.35, slogan_y + 4.2, -0.3], 0.05, 23.0, [70.0, 72.0, 74.0]);
}
