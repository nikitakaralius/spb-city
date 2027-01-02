use gpu::scene::{Attribute, Geometry};
use gpu::shaders::battle::air::shaders::{CANOPY_FRAG, CANOPY_VERT, PLANE_FRAG, PLANE_VERT, PROPELLER_DISC_FRAG, PROPELLER_DISC_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::js::to_fixed;
use shared::shader_text::{Define, with_defines};

use super::SwayingPlane;
use super::canopy_model::{CELLS, Piece, canopy_shape};
use super::gliders::Wing;
use super::plane_model::{Finish, PROPELLER, PROPELLER_RADIUS, SIZE, plane_shape};
use super::shape::paint;
use crate::shots::{Instance, InstanceLayer};

const LIMIT: usize = 32;
/// Главный цвет купола, второй и цвет полосы.
const COLORS: [[u32; 3]; 8] = [
    [0xe8402a, 0xf7f3e8, 0xffb21c],
    [0x1769d2, 0xf7f3e8, 0xff7a1a],
    [0xffc21a, 0x22252b, 0xe8402a],
    [0x17a673, 0xf3f0dc, 0x0d3f63],
    [0x8d3fd0, 0xffd23c, 0xf7f3e8],
    [0xff7a1a, 0x143a8c, 0xf7f3e8],
    [0xe2307e, 0x26d0c8, 0xf7f3e8],
    [0xf4f1e6, 0xe8402a, 0x143a8c],
];
const PATTERNS: f64 = 3.0;

fn solid(defines: String) -> MaterialOptions {
    MaterialOptions { defines, casts_shadow: false, is_reflected: false, ..MaterialOptions::default() }
}

/// Шейдер считает лопастями вершины, у которых вид поверхности между этими числами.
pub(crate) fn blade_defines() -> String {
    let blade = f64::from(Finish::Blade as u8);
    with_defines("", &[("BLADE_KIND_FROM", Define::Number(blade - 0.5)), ("BLADE_KIND_TO", Define::Number(blade + 0.5))])
}

/// Чей это кусок сетки: шейдеру вид приходит дробным числом `k`.
fn is_piece(piece: Piece) -> String {
    let kind = f64::from(piece as u8);
    format!("(k>{}&&k<{})", to_fixed(kind - 0.5, 1), to_fixed(kind + 0.5, 1))
}

pub fn canopy_defines() -> String {
    let pieces = [
        ("IS_CLOTH", Piece::Cloth),
        ("IS_PILOT", Piece::Pilot),
        ("IS_SEAT", Piece::Seat),
        ("IS_LINE", Piece::Line),
        ("IS_STRAP", Piece::Strap),
    ]
    .map(|(name, piece)| (name, is_piece(piece)));
    let vector = |color: u32| format!("vec3f({})", paint(color).map(|value| to_fixed(value, 4)).join(","));
    let colors = COLORS.as_flattened().iter().map(|&color| vector(color)).collect::<Vec<_>>().join(",");
    let middle = to_fixed((CELLS as f64 - 1.0) / 2.0, 1);
    let mut values: Vec<(&str, Define<'_>)> = pieces.iter().map(|(name, text)| (*name, Define::Text(text))).collect();
    values.extend([
        ("COLOR_SETS", Define::Number(COLORS.len() as f64)),
        ("COLOR_LIST", Define::Text(&colors)),
        ("PATTERNS", Define::Number(PATTERNS)),
        ("MIDDLE_CELL", Define::Text(&middle)),
    ]);
    with_defines("", &values)
}

/// Рисует самолёт и все парапланы. Сетки собираются, когда понадобятся.
#[derive(Default)]
pub struct AirLayers {
    plane: Option<[InstanceLayer; 2]>,
    canopies: Option<InstanceLayer>,
}

impl AirLayers {
    pub fn show_plane(&mut self, scene: &mut Scene, plane: Option<&SwayingPlane>) {
        if self.plane.is_none() && plane.is_none() {
            return;
        }
        let layers = self.plane.get_or_insert_with(|| [plane_body(scene), propeller_disc(scene)]);
        let instance =
            plane.map(|SwayingPlane { place, bank, pitch }| [[place.x, place.height, -place.y, place.yaw], [SIZE, *bank, *pitch, 0.0]]);
        for layer in layers {
            layer.show(scene, instance.as_slice());
        }
    }

    /// `is_plain`: людей не рисуют, под куполом нужна простая фигурка.
    pub fn show_canopies(&mut self, scene: &mut Scene, wings: &[Wing], is_plain: bool) {
        if self.canopies.is_none() && wings.is_empty() {
            return;
        }
        let layer = self.canopies.get_or_insert_with(|| {
            InstanceLayer::new(scene, canopy_shape().geometry(), LIMIT, (CANOPY_VERT, CANOPY_FRAG), &solid(canopy_defines()))
        });
        let instance = |wing: &Wing| -> Instance {
            let kind = if wing.is_flying { f64::from(u8::from(is_plain)) } else { 2.0 };
            [[wing.x, wing.shoulders, -wing.y, wing.heading], [wing.open, wing.bank, wing.id as f64, kind]]
        };
        layer.show(scene, &wings.iter().map(instance).collect::<Vec<_>>());
    }
}

fn plane_body(scene: &mut Scene) -> InstanceLayer {
    InstanceLayer::new(scene, plane_shape().geometry(), 1, (PLANE_VERT, PLANE_FRAG), &solid(blade_defines()))
}

fn propeller_disc(scene: &mut Scene) -> InstanceLayer {
    let defines = [("DISC_RADIUS", Define::Number(PROPELLER_RADIUS)), ("DISC_AT", Define::Number(PROPELLER))];
    let options = MaterialOptions { is_transparent: true, depth_write: false, render_order: 5.0, ..solid(with_defines("", &defines)) };
    InstanceLayer::new(scene, square(), 1, (PROPELLER_DISC_VERT, PROPELLER_DISC_FRAG), &options)
}

/// Квадрат от -1 до 1.
pub(crate) fn square() -> Geometry {
    let corners = vec![-1f32, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
    Geometry::new().with("position", Attribute::vertices(corners, 2)).with_index(vec![0u16, 1, 2, 0, 2, 3])
}
