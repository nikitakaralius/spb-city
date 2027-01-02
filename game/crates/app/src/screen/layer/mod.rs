//! Панели на видеокарте. Каждая лежит своей картинкой: сменилось содержимое, рисуется заново; сдвинулась, поехала только картинка.

use std::any::Any;

use canvas::Studio;
use gpu::draw::{Overlay, Renderer};
use gpu::scene::{
    Attribute, Blend, Blending, Geometry, GeometryKey, Material, MaterialKey, Node, NodeKey, PixelFormat, Pixels, Sampling, Side, Store,
    Texture, TextureKey, Uniforms, View,
};
use gpu::{BlendFactor, BlendOperation};
use indexmap::IndexMap;
use shared::js::round;
use shared::math::Mat4;

use super::draw::shadow::{cast, premultiply};
use super::draw::{Brush, Frame, Shadow};

const MOST_RATIO: f64 = 2.0;
/// Столько кадров картинка спрятанной панели ещё хранится: прицел и подсказки появляются и пропадают часто.
const KEPT: u32 = 600;
const OVER: Blend = Blend { source: BlendFactor::One, target: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add, alpha: None };

/// Содержимое панели: пока оно равно прошлому, картинка не перерисовывается.
pub trait Face: PartialEq + 'static {
    const SHADOW: Option<Shadow> = None;
    /// Точек картинки в точке страницы, если панели хватит меньше, чем у экрана.
    const RATIO: Option<f64> = None;

    fn size(&self, ruler: &mut Brush) -> [f64; 2];
    fn paint(&self, brush: &mut Brush);
}

/// Где панель на странице.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: [f64; 2],
    /// Какая точка панели встаёт в `at`, в долях: `[0.5, 1.0]` середина нижнего края.
    pub anchor: [f64; 2],
    pub scale: f64,
    /// По часовой стрелке, радианы.
    pub turn: f64,
    pub opacity: f64,
    /// Наклон в пространстве, как `matrix3d` со своей серединой.
    pub tilt: Option<Mat4>,
}

impl Place {
    pub const fn new(x: f64, y: f64, anchor: [f64; 2]) -> Self {
        Self { at: [x, y], anchor, scale: 1.0, turn: 0.0, opacity: 1.0, tilt: None }
    }

    pub const fn faded(self, opacity: f64) -> Self {
        Self { opacity, ..self }
    }

    pub const fn scaled(self, scale: f64) -> Self {
        Self { scale, ..self }
    }

    pub const fn turned(self, turn: f64) -> Self {
        Self { turn, ..self }
    }

    pub const fn tilted(self, tilt: Mat4) -> Self {
        Self { tilt: Some(tilt), ..self }
    }

    fn is_flat(&self) -> bool {
        self.scale == 1.0 && self.turn == 0.0 && self.tilt.is_none()
    }
}

/// Имя панели и её номер среди одинаковых.
type Slot = (&'static str, usize);

struct Piece {
    face: Box<dyn Any>,
    size: [f64; 2],
    margin: f64,
    /// Точек картинки в точке страницы.
    ratio: f64,
    dots: [u32; 2],
    texture: TextureKey,
    material: MaterialKey,
    node: NodeKey,
    place: Option<Place>,
    unused: u32,
}

/// Все панели одного экрана.
pub struct Layer {
    studio: Studio,
    ruler: Brush,
    scene: NodeKey,
    corners: GeometryKey,
    pieces: IndexMap<Slot, Piece>,
    shown: Vec<Slot>,
    wanted: Vec<Slot>,
    size: [f64; 2],
    ratio: f64,
    is_changed: bool,
    overlay: Overlay,
    dots: [u32; 2],
    has_gun: bool,
    /// Сколько панелей перерисовано с начала: чтобы видеть лишнюю работу.
    pub painted: u32,
}

impl Layer {
    pub fn new(store: &mut Store, studio: Studio) -> Self {
        let corners = Geometry::new()
            .with("position", Attribute::vertices(vec![0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2))
            .with_index(vec![0u16, 2, 1, 1, 2, 3]);
        Self {
            ruler: Brush::new(&studio, [1.0, 1.0], 0.0, 1.0),
            studio,
            scene: store.add_node(Node::scene()),
            corners: store.add_geometry(corners),
            pieces: IndexMap::new(),
            shown: Vec::new(),
            wanted: Vec::new(),
            size: [1.0, 1.0],
            ratio: 1.0,
            is_changed: true,
            overlay: Overlay::new(store, 1, 1),
            dots: [1, 1],
            has_gun: false,
            painted: 0,
        }
    }

    /// Начинает кадр: размер страницы и точек экрана в её точке.
    pub fn begin(&mut self, store: &mut Store, size: [f64; 2], ratio: f64) {
        let ratio = ratio.clamp(0.25, MOST_RATIO);
        if ratio != self.ratio {
            for (_, piece) in std::mem::take(&mut self.pieces) {
                piece.remove(store);
            }
            self.shown.clear();
        }
        self.is_changed |= size != self.size || ratio != self.ratio;
        (self.size, self.ratio) = (size, ratio);
        self.wanted.clear();
    }

    pub const fn size(&self) -> [f64; 2] {
        self.size
    }

    pub const fn ratio(&self) -> f64 {
        self.ratio
    }

    pub const fn studio(&self) -> &Studio {
        &self.studio
    }

    /// Мерка для текста.
    pub const fn ruler(&mut self) -> &mut Brush {
        &mut self.ruler
    }

    /// Показывает панель в этом кадре. Возвращает, где она легла. Кто позже, тот выше.
    pub fn put(&mut self, store: &mut Store, slot: Slot, face: impl Face, place: Place) -> Frame {
        let size = match self.pieces.get(&slot) {
            Some(piece) if is_same(&*piece.face, &face) => piece.size,
            _ => self.repaint(store, slot, face),
        };
        let piece = &mut self.pieces[&slot];
        piece.unused = 0;
        if piece.place != Some(place) || self.is_changed {
            piece.place = Some(place);
            let matrix =
                clip_matrix(&place, size, piece.margin, piece.dots.map(|side| f64::from(side) / piece.ratio), self.size, self.ratio);
            let uniforms = &store[piece.material].uniforms;
            uniforms.set("uPlace", matrix);
            uniforms.set("uOpacity", place.opacity);
            self.is_changed = true;
        }
        if place.opacity > 0.0 && size[0] > 0.0 {
            self.wanted.push(slot);
        }
        Frame::new(place.at[0] - size[0] * place.anchor[0], place.at[1] - size[1] * place.anchor[1], size[0], size[1])
    }

    fn repaint<F: Face>(&mut self, store: &mut Store, slot: Slot, face: F) -> [f64; 2] {
        let size = face.size(&mut self.ruler);
        let ratio = F::RATIO.unwrap_or(self.ratio);
        let margin = F::SHADOW.map_or(0.0, |shadow| shadow.reach().ceil());
        let mut brush = Brush::new(&self.studio, size, margin, ratio);
        face.paint(&mut brush);
        let image = brush.canvas.image_data();
        let mut pixels = image.data;
        premultiply(&mut pixels);
        if let Some(shadow) = F::SHADOW {
            cast(&mut pixels, image.width as usize, &shadow, ratio);
        }
        let dots = [image.width, image.height];
        self.painted += 1;
        self.is_changed = true;
        let pixels = Pixels::Bytes(pixels);
        if let Some(piece) = self.pieces.get_mut(&slot) {
            (piece.face, piece.size, piece.margin, piece.place) = (Box::new(face), size, margin, None);
            if piece.dots == dots {
                store[piece.texture].set_pixels(pixels);
            } else {
                store.remove_texture(piece.texture);
                piece.dots = dots;
                piece.texture = store.add_texture(panel_texture(dots, pixels));
                store[piece.material].uniforms.set("uPanel", piece.texture);
            }
        } else {
            let texture = store.add_texture(panel_texture(dots, pixels));
            let material = store.add_material(panel_material(texture));
            let node = store.add_node(Node::mesh(self.corners, material).fixed());
            self.pieces
                .insert(slot, Piece { face: Box::new(face), size, margin, ratio, dots, texture, material, node, place: None, unused: 0 });
        }
        size
    }

    /// Складывает панели в сцену и говорит, изменилось ли что-нибудь.
    pub fn end(&mut self, store: &mut Store) -> bool {
        if self.wanted != self.shown {
            store.clear_children(self.scene);
            for slot in &self.wanted {
                store.attach(self.scene, self.pieces[slot].node);
            }
            self.shown.clone_from(&self.wanted);
            self.is_changed = true;
        }
        for piece in self.pieces.values_mut() {
            piece.unused += 1;
        }
        self.pieces.retain(|_, piece| {
            let is_kept = piece.unused < KEPT;
            if !is_kept {
                piece.remove(store);
            }
            is_kept
        });
        std::mem::take(&mut self.is_changed)
    }

    /// Рисует панели поверх кадра. `gun`: сцена оружия, она ложится под панели; `GunOverlay::show` тогда не зовут.
    pub fn render(&mut self, renderer: &mut Renderer, store: &mut Store, gun: Option<NodeKey>) {
        let is_changed = self.end(store);
        if !is_changed && gun.is_none() && !self.has_gun {
            return;
        }
        let dots = self.size.map(|side| round(side * self.ratio).max(1.0) as u32);
        if dots != self.dots {
            self.dots = dots;
            self.overlay.set_size(store, dots[0], dots[1]);
        }
        let both = store.add_node(Node::scene());
        for scene in gun.into_iter().chain([self.scene]) {
            store.attach(both, scene);
        }
        self.overlay.render(renderer, store, both, &View::default());
        store.clear_children(both);
        store.remove_node(both);
        self.has_gun = gun.is_some();
        // пока шейдеры собираются, сетки пропускаются: кадр надо повторить
        self.is_changed = renderer.is_busy();
    }

    /// Рисует на кадре с точно такими же панелями ещё раз: нужно, если кадр под ними сбросили.
    pub const fn spoil(&mut self) {
        self.is_changed = true;
    }
}

impl Piece {
    fn remove(&self, store: &mut Store) {
        store.detach(self.node);
        store.remove_node(self.node);
        store.remove_material(self.material);
        store.remove_texture(self.texture);
    }
}

fn is_same<F: Face>(old: &dyn Any, new: &F) -> bool {
    old.downcast_ref::<F>().is_some_and(|old| old == new)
}

fn panel_texture([width, height]: [u32; 2], pixels: Pixels) -> Texture {
    Texture::new(width, height, PixelFormat::Rgba8, pixels).with_sampling(Sampling::SMOOTH).freed_after_upload()
}

fn panel_material(texture: TextureKey) -> Material {
    let uniforms = Uniforms::new().with("uPlace", Mat4::default()).with("uPanel", texture).with("uOpacity", 1);
    Material::new(include_str!("piece.vert.wgsl"), include_str!("piece.frag.wgsl")).flat().with_uniforms(uniforms).with(|material| {
        material.side = Side::Double;
        material.blending = Blending::Custom(OVER);
    })
}

/// Из долей картинки в место на экране. `whole`: размер картинки вместе с полями.
fn clip_matrix(place: &Place, size: [f64; 2], margin: f64, whole: [f64; 2], screen: [f64; 2], ratio: f64) -> Mat4 {
    let mut corner = [0, 1].map(|axis| place.at[axis] - size[axis] * place.anchor[axis] - margin);
    if place.is_flat() {
        corner = corner.map(|side| round(side * ratio) / ratio);
    }
    let to_clip = Mat4::translation(-1.0, 1.0, 0.0) * Mat4::scaling(2.0 / screen[0], -2.0 / screen[1], 1.0);
    let picture = Mat4::translation(corner[0], corner[1], 0.0) * Mat4::scaling(whole[0], whole[1], 1.0);
    if place.is_flat() {
        return to_clip * picture;
    }
    let turn = place.tilt.unwrap_or_else(|| Mat4::rotation_z(place.turn) * Mat4::scaling(place.scale, place.scale, 1.0));
    let [x, y] = place.at;
    // глубина от наклона не нужна: панели лежат по порядку
    let flatten = Mat4::scaling(1.0, 1.0, 0.0);
    to_clip * flatten * Mat4::translation(x, y, 0.0) * turn * Mat4::translation(-x, -y, 0.0) * picture
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::math::Vec3;

    #[test]
    fn clip_matrix_corner_panel_covers_its_corner() {
        // Arrange
        let place = Place::new(100.0, 50.0, [1.0, 1.0]);

        // Act
        let matrix = clip_matrix(&place, [100.0, 50.0], 0.0, [100.0, 50.0], [200.0, 100.0], 2.0);

        // Assert
        assert_eq!(matrix.transform_point(Vec3::new(0.0, 0.0, 0.0)), Vec3::new(-1.0, 1.0, 0.0));
        assert_eq!(matrix.transform_point(Vec3::new(1.0, 1.0, 0.0)), Vec3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn clip_matrix_turned_panel_keeps_its_anchor() {
        // Arrange
        let place = Place::new(60.0, 40.0, [0.5, 0.5]).turned(1.0).scaled(3.0);

        // Act
        let matrix = clip_matrix(&place, [20.0, 10.0], 4.0, [28.0, 18.0], [200.0, 100.0], 1.0);

        // Assert
        let center = matrix.transform_point(Vec3::new(0.5, 0.5, 0.0));
        assert!((center.x + 0.4).abs() < 1e-12 && (center.y - 0.2).abs() < 1e-12);
    }
}
