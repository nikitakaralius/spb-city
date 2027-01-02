//! Узоры поверхностей: рецепты слоёв и тексты шейдеров, которые их пекут.

use gpu::draw::{BakeShaders, Recipe};
use gpu::scene::{PixelFormat, Pixels, Shape, Texture};
use gpu::shaders::engine::page::render::shaders::{
    BAKE_TRIANGLE_VERT, HEIGHT_PACK_MAIN, MATERIAL_BAKE_HEADER, NORMAL_OCCLUSION_FRAG, PLAIN_PACK_MAIN, materials,
};
use std::fmt::Display;

pub const LAYERS: usize = 17;
/// Слой с шумом: он хранит числа, а не рельеф.
const NOISE_LAYER: usize = 13;

/// Метров в плитке, глубина рельефа, сила затенения, сила уклона, узор.
const RECIPES: [(f64, f64, f64, f64, &str); LAYERS] = [
    (3., 0.012, 240., 1., materials::PLASTER),
    (4., 0.05, 75., 1., materials::PEELING_PLASTER),
    (1.5, 0.012, 300., 1., materials::GRANITE),
    (2., 0.02, 150., 1., materials::ASPHALT),
    (2.4, 0.06, 26., 1., materials::COBBLESTONE),
    (3., 0.02, 90., 1., materials::PAVING_SLABS),
    (3., 0.035, 75., 1., materials::BRICK),
    (2.4, 0.06, 22., 1., materials::METAL_ROOF),
    (3., 0.012, 200., 1., materials::CONCRETE),
    (4., 1., 0., 0., materials::DIRT_STREAKS),
    (2., 0.09, 20., 0.55, materials::GRASS),
    (2., 0.05, 20., 1., materials::SOIL),
    (4., 0.3, 0., 1., materials::RIPPLES),
    (16., 1., 0., 0., materials::NOISE),
    (1., 0.09, 22., 1., materials::BARK),
    (2., 0.004, 0., 1., materials::MARBLE),
    (8., 0.02, 0., 1., materials::CRACKS),
];

pub const BAKE_SHADERS: BakeShaders = BakeShaders { vertex: BAKE_TRIANGLE_VERT, slopes: NORMAL_OCCLUSION_FRAG };

/// Рецепты для [`gpu::draw::MaterialBaker`].
pub fn recipes() -> Vec<Recipe> {
    let recipe = |(layer, &(tile, depth, occlusion, slope, source)): (usize, &(f64, f64, f64, f64, &str))| {
        let pack = if layer == NOISE_LAYER { PLAIN_PACK_MAIN } else { HEIGHT_PACK_MAIN };
        Recipe { tile, depth, occlusion, slope, shader: [MATERIAL_BAKE_HEADER, &fold_noise(source), pack].concat() }
    };
    RECIPES.iter().enumerate().map(recipe).collect()
}

/// Гладкие слои по одной точке: ими покрыт город, пока узоры не испеклись.
pub fn blank_materials() -> Texture {
    let is_full = |i: usize| (i % 4 == 2 && i / 4 != NOISE_LAYER) || i == LAYERS * 4 - 1;
    let dots = (0..LAYERS * 4).map(|i| if is_full(i) { 255 } else { 128 }).collect();
    Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(dots)).with_shape(Shape::Layers(LAYERS as u32))
}

/// Насколько подробно печь.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BakeDetail {
    /// сторона слоя в точках
    pub pixels: u32,
    pub anisotropy: u16,
}

impl BakeDetail {
    /// materials: ступень «Материалы» из меню от 0 до 2, level: уровень качества от 0 до 3, is_weak: телефон или
    /// видеокарты нет. Сменился ответ: печь заново.
    pub fn new(materials: usize, level: usize, is_weak: bool) -> Self {
        let pixels = match materials {
            _ if is_weak => 256,
            0 => 256,
            2.. if level > 2 => 1024,
            _ => 512,
        };
        Self { pixels, anisotropy: [4, 8, 16][materials] }
    }
}

/// Одинаковые вызовы, собранные в списки.
#[derive(Default)]
struct Calls {
    noises: Vec<String>,
    cracks: Vec<Crack>,
    /// ячейки, зерно и размер
    pits: Vec<[String; 3]>,
}

struct Crack {
    cells: u32,
    width: String,
    seed: u32,
    noise: usize,
    width_noise: usize,
}

impl Calls {
    fn noise(&mut self, [x, y, octaves, seed]: [u32; 4]) -> usize {
        let call = format!("vec4i({x}, {y}, {octaves}, {seed})");
        self.noises.iter().position(|known| *known == call).unwrap_or_else(|| {
            self.noises.push(call);
            self.noises.len() - 1
        })
    }

    fn fold_crack(&mut self, arguments: &str) -> Option<String> {
        let (cells, rest) = arguments.strip_prefix("vec2i(")?.split_once("), ")?;
        let (width, seed) = rest.split_once(", ")?;
        let [cells, seed] = [cells.parse().ok()?, seed.parse().ok()?];
        width.parse::<f64>().ok()?;
        let mut distortion = |shift| self.noise([cells * 2, cells * 2, 4, seed + shift]);
        let (noise, width_noise) = (distortion(5), distortion(9));
        self.cracks.push(Crack { cells, width: width.to_owned(), seed, noise, width_noise });
        Some(format!("cracks[{}]", self.cracks.len() - 1))
    }

    fn fold_pit(&mut self, arguments: &str) -> Option<String> {
        let parts: Vec<&str> = arguments.split(", ").collect();
        let [cells, seed, size] = parts[..] else { return None };
        cells.parse::<u32>().and(seed.parse::<u32>()).ok()?;
        size.parse::<f64>().ok()?;
        self.pits.push([cells, seed, size].map(str::to_owned));
        Some(format!("pits[{}]", self.pits.len() - 1))
    }

    fn fold_noise(&mut self, arguments: &str) -> Option<String> {
        let (cells, rest) = arguments.strip_prefix("vec2i(")?.split_once("), ")?;
        let (x, y) = cells.split_once(", ").unwrap_or((cells, cells));
        let (octaves, seed) = rest.split_once(", ")?;
        let call = [x.parse().ok()?, y.parse().ok()?, octaves.parse().ok()?, seed.parse().ok()?];
        Some(format!("noises[{}]", self.noise(call)))
    }

    fn prelude(&self) -> String {
        let mut text = String::new();
        if !self.noises.is_empty() {
            text += &constants("NOISES", "vec4i", &self.noises);
            text += &cycle("noises", self.noises.len(), "fb(u, NOISES[i].xy, NOISES[i].z, NOISES[i].w)");
        }
        if !self.cracks.is_empty() {
            let describe = |crack: &Crack| format!("vec4i({}, {}, {}, {})", crack.cells, crack.seed, crack.noise, crack.width_noise);
            text += &constants("CRACKS", "vec4i", &self.cracks.iter().map(describe).collect::<Vec<_>>());
            text += &constants("CRACK_WIDTHS", "f32", &self.cracks.iter().map(|crack| &crack.width).collect::<Vec<_>>());
            let call = "cf(u, CRACKS[i].xx, CRACK_WIDTHS[i], CRACKS[i].y, noises[CRACKS[i].z], noises[CRACKS[i].w])";
            text += &cycle("cracks", self.cracks.len(), call);
        }
        if !self.pits.is_empty() {
            let describe = |[cells, seed, _]: &[String; 3]| format!("vec2i({cells}, {seed})");
            text += &constants("PITS", "vec2i", &self.pits.iter().map(describe).collect::<Vec<_>>());
            text += &constants("PIT_SIZES", "f32", &self.pits.iter().map(|[_, _, size]| size).collect::<Vec<_>>());
            text += &cycle("pits", self.pits.len(), "pt(u, PITS[i].x, PITS[i].y, PIT_SIZES[i])");
        }
        text
    }
}

fn constants(name: &str, kind: &str, values: &[impl Display]) -> String {
    let list: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("  const {name} = array<{kind}, {}>({});\n", list.len(), list.join(", "))
}

fn cycle(name: &str, count: usize, value: &str) -> String {
    format!("  var {name}: array<f32, {count}>;\n  for (var i = 0; i < {count} + uI; i++) {{\n    {name}[i] = {value};\n  }}\n")
}

/// Подменяет вызовы `name(u, ...)`. Незнакомые, от которых `fold` отказался, остаются как были.
fn fold_calls(source: &str, name: &str, mut fold: impl FnMut(&str) -> Option<String>) -> String {
    let opening = format!("{name}(u, ");
    let mut text = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(at) = rest.find(&opening) {
        let (before, call) = rest.split_at(at);
        text += before;
        let arguments = &call[opening.len()..];
        let is_word_start = !before.ends_with(|letter: char| letter.is_ascii_alphanumeric() || letter == '_');
        let mut depth = 1;
        let end = arguments.find(|letter| {
            depth += i32::from(letter == '(') - i32::from(letter == ')');
            depth == 0
        });
        let folded = end.filter(|_| is_word_start).and_then(|end| Some((fold(&arguments[..end])?, end + 1)));
        if let Some((folded, length)) = folded {
            text += &folded;
            rest = &arguments[length..];
        } else {
            text += &opening;
            rest = arguments;
        }
    }
    text + rest
}

/// Сворачивает одинаковые вызовы шума в циклы: видеокарте так собирать шейдер гораздо быстрее.
fn fold_noise(source: &str) -> String {
    const ENTRY: &str = "fn L(u: vec2f) -> vec4f {\n";
    let Some(start) = source.find(ENTRY).map(|at| at + ENTRY.len()) else { return source.to_owned() };
    let mut calls = Calls::default();
    let body = fold_calls(&source[start..], "cr", |arguments| calls.fold_crack(arguments));
    let body = fold_calls(&body, "pt", |arguments| calls.fold_pit(arguments));
    let body = fold_calls(&body, "fb", |arguments| calls.fold_noise(arguments));
    [&source[..start], &calls.prelude(), &body].concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::digest::Digest;

    #[test]
    fn recipes_every_layer_matches_old_game() {
        // Arrange
        let expected: Vec<String> = serde_json::from_str(include_str!("material_bake.json")).unwrap();

        // Act
        let made: Vec<String> = recipes()
            .iter()
            .map(|recipe| {
                let numbers = [recipe.tile, recipe.depth, recipe.occlusion, recipe.slope];
                Digest::new().numbers(&numbers).text(&recipe.shader).hex()
            })
            .collect();

        // Assert
        assert_eq!(made, expected);
    }

    #[test]
    fn blank_materials_every_layer_looks_straight_up() {
        // Arrange
        let texture = blank_materials();

        // Act
        let Some(Pixels::Bytes(dots)) = texture.pixels() else { panic!("точки на месте") };

        // Assert
        let layer = |layer: usize| [dots[layer * 4], dots[layer * 4 + 1], dots[layer * 4 + 2], dots[layer * 4 + 3]];
        assert_eq!([0, 13, 16].map(layer), [[128, 128, 255, 128], [128; 4], [128, 128, 255, 255]]);
    }

    #[test]
    fn bake_detail_follows_settings_and_device() {
        // Arrange
        let cases = [(0, 0, false), (1, 1, false), (2, 2, false), (2, 3, false), (2, 3, true)];

        // Act
        let details = cases.map(|(materials, level, is_weak)| BakeDetail::new(materials, level, is_weak));

        // Assert
        assert_eq!(details.map(|detail| detail.pixels), [256, 512, 512, 1024, 256]);
        assert_eq!(details.map(|detail| detail.anisotropy), [4, 8, 16, 16, 16]);
    }
}
