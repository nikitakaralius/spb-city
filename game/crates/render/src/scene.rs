use crate::frame_view::FrameView;
use crate::landmarks::{Landmark, limit_landmarks};
use crate::material_bake::blank_materials;
use crate::materials::{MaterialOptions, Materials, ShaderText};
use crate::meshes::{Blocks, Mesh, MeshKey, Meshes};
use crate::occlusion::HorizonOcclusion;
use crate::pass::{Casters, Pass, PassKind, PassLook};
use crate::quality::Graphics;
use crate::shared_uniforms::SharedUniforms;
use crate::sight::Sides;
use crate::tiles::{DrawnTile, Tiles};
use gpu::scene::{Geometry, GeometryKey, Group, MaterialKey, Node, NodeKey, Store, Uniforms};
use gpu::shaders::engine::page::shaders::{WALL_FRAG, WALL_VERT};
use shared::city::{City, TILE_SIZE};
use shared::js;
use shared::math::length3;
use std::collections::VecDeque;
use std::f64::consts::PI;
use std::sync::Arc;

/// Отбор за проход: столько сеток помещается в ключ сортировки.
const ORDER_SPAN: f64 = 8192.;
/// Во сколько раз взгляд на плитку шире её самой: стены и деревья торчат за край.
const TILE_REACH: f64 = 312.;
const TILE_CENTER_REACH: f64 = 264.;
/// До какого расстояния глубину стен рисуют заранее.
const PREPASS_DISTANCE: f64 = 500.;

/// Всё, что рисуют проходы: сетки, плитки, памятники, материалы и общие значения. Видеокарты не знает.
pub struct Scene {
    pub store: Store,
    pub shared: SharedUniforms,
    pub graphics: Graphics,
    pub materials: Materials,
    pub meshes: Meshes,
    pub tiles: Tiles,
    pub landmarks: Vec<Landmark>,
    pub occlusion: HorizonOcclusion,
    /// узлы, которые рисуют в каждом проходе кроме теней: искры, частицы, надписи. Дети этого узла
    pub extras: NodeKey,
    /// вода: сама в себе не отражается
    pub water: Option<MeshKey>,
    /// отражения без простых материалов
    pub is_mirror_plain: bool,
    /// до какого расстояния рисовать глубину стен заранее, м; ноль: не рисовать
    pub prepass_distance: f64,
    /// размер картинки
    pub size: (u32, u32),
    prepass_material: Option<MaterialKey>,
    /// сетки, которые ещё никто не показывает: их заменят на месте, когда они будут в видеокарте
    ahead: VecDeque<Sending>,
    /// место уже ждут: показывать сетки, не дожидаясь загрузки
    pub(crate) is_hurried: bool,
}

/// Сетка на загрузку и чем её будут рисовать.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sending {
    pub geometry: GeometryKey,
    pub material: MaterialKey,
}

/// Что решает отбор одного прохода.
struct Selection<'a> {
    look: &'a PassLook<'a>,
    casters: Casters,
    /// мельче этой доли расстояния не рисуем
    min_size: f64,
    is_light: bool,
    /// с какого расстояния сетку рисуют без мелочей
    simplify_distance: f64,
    player: [f64; 2],
    camera_height: f64,
    /// сетки плитки, а не отдельные
    is_from_tile: bool,
    is_tile_center_seen: bool,
}

impl Scene {
    pub fn new(shared: SharedUniforms, graphics: Graphics, city: Option<Arc<City>>) -> Self {
        let mut store = Store::new();
        let extras = store.add_node(Node::scene());
        shared.patterns.set(store.add_texture(blank_materials()));
        Self {
            materials: Materials::new(shared.all(), &graphics),
            store,
            shared,
            graphics,
            meshes: Meshes::default(),
            tiles: Tiles::default(),
            landmarks: Vec::new(),
            occlusion: HorizonOcclusion::new(city),
            extras,
            water: None,
            is_mirror_plain: false,
            prepass_distance: PREPASS_DISTANCE,
            size: (1, 1),
            prepass_material: None,
            ahead: VecDeque::new(),
            is_hurried: true,
        }
    }

    /// Добавляет сетку в общий список. Плитка потом забирает свои через `Meshes::claim_since`.
    pub fn add_mesh(
        &mut self,
        geometry: GeometryKey,
        shaders: (ShaderText, ShaderText),
        uniforms: &Uniforms,
        options: &MaterialOptions,
    ) -> MeshKey {
        self.meshes.add(&mut self.store, &mut self.materials, geometry, shaders, uniforms, options)
    }

    /// Добавляет неподвижный узел, пока невидимый.
    pub fn add_hidden(&mut self, node: Node, order: f64) -> NodeKey {
        let node = node.fixed().with(|node| {
            node.render_order = order;
            node.is_visible = false;
        });
        self.store.add_child(self.extras, node)
    }

    pub fn drop_mesh(&mut self, mesh: MeshKey) {
        self.meshes.drop(&mut self.store, &mut self.materials, mesh);
    }

    /// Загрузить геометрию заранее: потом она заменит нынешнюю у этой сетки.
    pub fn send_ahead(&mut self, geometry: GeometryKey, mesh: MeshKey) {
        self.ahead.push_back(Sending { geometry, material: self.meshes[mesh].main });
    }

    /// Можно показывать: геометрия в видеокарте или её ждут так срочно, что догрузят при рисовании.
    pub fn is_sent(&self, geometry: GeometryKey) -> bool {
        self.is_hurried || self.store.geometry(geometry).is_none_or(Geometry::is_uploaded)
    }

    /// Сколько сеток ещё не в видеокарте.
    pub fn unsent(&self) -> usize {
        self.ahead.len() + self.meshes.queued()
    }

    pub(crate) fn next_to_send(&mut self) -> Option<Sending> {
        while let Some(&next) = self.ahead.front() {
            if self.store.geometry(next.geometry).is_some() && self.store.material(next.material).is_some() {
                return Some(next);
            }
            self.ahead.pop_front();
        }
        while let Some(key) = self.meshes.next_queued() {
            let Mesh { node, main, .. } = self.meshes[key];
            match self.store[node].geometry() {
                Some(geometry) => return Some(Sending { geometry, material: main }),
                None => self.meshes.finish_queued(),
            }
        }
        None
    }

    /// То, что называл [`Self::next_to_send`], уже в видеокарте.
    pub(crate) fn finish_sending(&mut self) {
        if self.ahead.pop_front().is_none() {
            self.meshes.finish_queued();
        }
    }

    pub fn create_material(&mut self, shaders: (ShaderText, ShaderText), uniforms: &Uniforms, options: &MaterialOptions) -> MaterialKey {
        self.materials.create(&mut self.store, shaders.0, shaders.1, uniforms, options)
    }

    pub fn limit_landmarks(&mut self, level: Option<usize>) {
        limit_landmarks(&self.landmarks, &mut self.store, &mut self.meshes, level);
    }

    /// Отбирает сетки прохода и выстраивает их: в тенях по материалу, в остальных по порядку и расстоянию.
    pub fn select(&mut self, pass: &mut Pass<'_>, view: &FrameView) -> Vec<MeshKey> {
        let sides = Sides::new(&self.shared.to_screen.mat4(), pass.has_water_cut);
        if pass.kind != PassKind::Shadow {
            let (eye, camera) = (pass.eye, pass.view.world.position());
            let is_enabled = !self.occlusion.is_off && (eye.x - camera.x).abs() + (eye.z - camera.z).abs() < 0.5;
            self.occlusion.set_eye([eye.x, -eye.z, eye.y], is_enabled);
        }
        let occlusion = std::mem::take(&mut self.occlusion);
        let look = PassLook { kind: pass.kind, cascade: pass.cascade, sides, occlusion: &occlusion };
        let height = f64::from(self.size.1);
        let is_light = self.graphics.is_light_desktop();
        let min_size = if pass.kind == PassKind::Shadow { 0. } else { (js::tan(pass.fov * PI / 360.) / height) * 1.2 };
        let mut selection = Selection {
            look: &look,
            casters: pass.casters,
            min_size,
            is_light,
            simplify_distance: (if !is_light {
                600.
            } else if view.eye_height > 30. {
                320.
            } else {
                190.
            }) * js::clamp(height / 900., 1., 2.),
            player: [view.x, view.y],
            camera_height: view.camera_height,
            is_from_tile: false,
            is_tile_center_seen: false,
        };
        let mut drawn = Vec::new();
        for at in 0..self.meshes.loose().len() {
            let key = self.meshes.loose()[at];
            self.consider(&selection, key, &mut drawn);
        }
        if pass.casters != Casters::Moving {
            selection.is_from_tile = true;
            self.select_tiles(&mut selection, &mut drawn);
        }
        self.occlusion = occlusion;
        drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut drawn: Vec<MeshKey> = drawn.into_iter().map(|(_, key)| key).collect();
        if let Some(split) = pass.split.as_deref_mut() {
            split.cut(&self.store, &mut self.meshes, &mut drawn);
        }
        drawn
    }

    fn select_tiles(&mut self, selection: &mut Selection<'_>, drawn: &mut Vec<(f64, MeshKey)>) {
        let look = selection.look;
        let is_seen =
            |tile: &DrawnTile| tile.is_ready.then_some(tile.cull_box).flatten().filter(|&cull| look.sides.see_block(cull, TILE_REACH));
        for at in 0..self.tiles.city.len() {
            let tile = &mut self.tiles.city[at];
            let Some(cull) = is_seen(tile) else { continue };
            if look.kind != PassKind::Shadow {
                let [x, y] = tile.origin;
                let far = TILE_SIZE + 6.;
                let top = js::max(tile.top, 26.) + 8.;
                tile.is_occluded = look.occlusion.is_box_hidden([x - 6., y - 6.], [x + far, y + far], top);
                if tile.is_occluded {
                    continue;
                }
            }
            selection.is_tile_center_seen = look.sides.see_block(cull, TILE_CENTER_REACH);
            for mesh in 0..self.tiles.city[at].meshes.len() {
                self.consider(selection, self.tiles.city[at].meshes[mesh], drawn);
            }
        }
        for at in 0..self.tiles.detail.len() {
            let (number, tile) = self.tiles.detail.get_index(at).expect("плитка на месте");
            let Some(cull) = is_seen(tile) else { continue };
            if look.kind != PassKind::Shadow && self.tiles.city.get(number).unwrap_or(tile).is_occluded {
                continue;
            }
            selection.is_tile_center_seen = look.sides.see_block(cull, TILE_CENTER_REACH);
            for mesh in 0..self.tiles.detail[at].meshes.len() {
                self.consider(selection, self.tiles.detail[at].meshes[mesh], drawn);
            }
        }
    }

    /// Берёт сетку в проход, если она нужна: выбирает участок, место и материал.
    fn consider(&mut self, selection: &Selection<'_>, key: MeshKey, drawn: &mut Vec<(f64, MeshKey)>) {
        if !self.is_needed(selection, key) {
            return;
        }
        let kind = selection.look.kind;
        let mesh = &self.meshes[key];
        let Some(geometry) = self.store[mesh.node].geometry() else { return };
        let range = match &mesh.parts {
            Some(_) => match self.choose_range(selection, mesh) {
                Some(range) => Some(range),
                None => return,
            },
            None => None,
        };
        if let Some((start, count)) = range {
            self.store[geometry].set_draw_range(start, count);
        }
        if let Some(origin) = &mesh.origin {
            let place = origin.vec3();
            let node = &mut self.store[mesh.node];
            node.matrix_world = node.matrix_world.with_position(place);
        }
        if let Some(blocks) = &mesh.blocks
            && !cull_blocks(blocks, &selection.look.sides, &mut self.store[geometry])
        {
            return;
        }
        let has_parts = mesh.blocks.is_some() || mesh.is_merged;
        let (material, lite) = self.choose_material(selection, key);
        let stand_in = self.materials.stand_in(material, lite);
        self.meshes.set_material(&mut self.store, key, material, has_parts);
        let mesh = &self.meshes[key];
        self.store[mesh.node].stand_in = stand_in;
        let rank = if kind == PassKind::Shadow {
            f64::from(self.store[material].id())
        } else {
            self.meshes.sort_rank(key) + js::min(900_000., (mesh.distance * 50.).trunc())
        };
        drawn.push((rank * ORDER_SPAN + drawn.len() as f64, key));
    }

    fn is_needed(&mut self, selection: &Selection<'_>, key: MeshKey) -> bool {
        let look = selection.look;
        let mesh = &mut self.meshes[key];
        if !mesh.is_on || !mesh.is_uploaded {
            return false;
        }
        if let Some(mut cut) = mesh.cut.take() {
            let is_kept = cut(look, &mut self.store);
            self.meshes[key].cut = Some(cut);
            if !is_kept {
                return false;
            }
        }
        let mesh = &self.meshes[key];
        let Some(geometry) = self.store[mesh.node].geometry().and_then(|geometry| self.store.geometry(geometry)) else { return false };
        if mesh.is_instanced()
            && (geometry.instances == Some(0) || (selection.is_from_tile && !selection.is_tile_center_seen && mesh.has_instance_data()))
        {
            return false;
        }
        let (sphere, bounds) = (geometry.sphere, mesh.bounds);
        match look.kind {
            PassKind::Shadow => {
                if mesh.depth.is_none()
                    || mesh.is_sky
                    || mesh.is_hidden
                    || look.cascade as i32 > mesh.last_shadow_cascade.unwrap_or(2)
                    || !self.casts_now(selection, key)
                {
                    return false;
                }
            }
            PassKind::Mirror => {
                if !mesh.is_reflected
                    || self.water == Some(key)
                    || mesh.distance > mesh.reflection_distance
                    || (selection.is_light && mesh.skips_far_reflection && mesh.distance > 40.)
                {
                    return false;
                }
            }
            PassKind::Main => {}
        }
        if !selection.is_from_tile
            && let Some(sphere) = sphere
        {
            let [x, y] = selection.player;
            let center = sphere.center;
            let is_tiny = || sphere.radius < selection.min_size * length3(center.x - x, center.y - selection.camera_height, center.z + y);
            if !look.sides.see_sphere(&sphere) || is_tiny() {
                return false;
            }
        }
        bounds.is_none_or(|bounds| look.sides.touch(bounds, 1.) && (look.kind == PassKind::Shadow || !look.is_hidden(bounds)))
    }

    /// Подходит ли отбрасывающий тень предмет этому проходу: стоит он или движется.
    fn casts_now(&mut self, selection: &Selection<'_>, key: MeshKey) -> bool {
        let cascade = selection.look.cascade;
        let is_simplified = (cascade > 0 || self.graphics.is_lean) && self.graphics.is_low_mobile();
        if selection.casters == Casters::All && !is_simplified {
            return true;
        }
        let is_moving = self.meshes.is_moving_caster(&self.store, &mut self.materials, key, selection.is_from_tile, selection.player);
        let fits = selection.casters == Casters::All || is_moving == (selection.casters == Casters::Moving);
        fits && !(is_simplified && ((cascade > 1 && self.meshes[key].parts.is_some()) || is_moving))
    }

    /// Участок индексов по расстоянию и проходу: откуда и сколько. None: рисовать нечего.
    fn choose_range(&self, selection: &Selection<'_>, mesh: &Mesh) -> Option<(usize, usize)> {
        let parts = mesh.parts?;
        let kind = selection.look.kind;
        let end = if mesh.is_swapped && kind == PassKind::Main { parts.compact_end.unwrap_or(usize::MAX) } else { parts.end };
        let far = selection.simplify_distance;
        let start = if self.graphics.device.is_mobile {
            0
        } else {
            match kind {
                PassKind::Shadow if selection.look.cascade > 1 && !mesh.is_swapped => parts.far_start,
                PassKind::Mirror => parts.far_start,
                PassKind::Main if mesh.distance > far * 1.5 => parts.far_start,
                PassKind::Main if mesh.distance > far => parts.middle_start,
                _ => 0,
            }
        };
        (end > start).then(|| (start, if end == usize::MAX { usize::MAX } else { end - start }))
    }

    /// Материал прохода и чем рисовать, пока он собирается.
    fn choose_material(&mut self, selection: &Selection<'_>, key: MeshKey) -> (MaterialKey, Option<MaterialKey>) {
        let kind = selection.look.kind;
        let is_weak = self.graphics.is_weak_and_low();
        let active = self.meshes.active_material(&mut self.store, &mut self.materials, key, is_weak);
        let mesh = &self.meshes[key];
        if kind == PassKind::Shadow {
            return (mesh.depth.unwrap_or(active), None);
        }
        if let Some(alternate) = mesh.alternate
            && kind == PassKind::Mirror
            && !self.is_mirror_plain
            && mesh.lite != Some(alternate)
        {
            return (if mesh.is_swapped { mesh.main } else { alternate }, Some(active));
        }
        let graphics = &self.graphics;
        let far_from = if mesh.is_ground && graphics.economy > 0 { graphics.far_ground } else { graphics.far_walls };
        match mesh.far {
            Some(far) if kind == PassKind::Main && graphics.device.is_integrated && graphics.level() < 2 && mesh.distance > far_from => {
                (far, Some(active))
            }
            _ => (active, mesh.lite),
        }
    }

    /// Ближние стены, нарисованные заранее только в глубину: закрытое ими потом не красят.
    pub(crate) fn prepass_nodes(&mut self) -> Vec<NodeKey> {
        if self.prepass_distance == 0. || self.graphics.device.is_apple_desktop {
            return vec![];
        }
        let material = match self.prepass_material {
            Some(material) => material,
            None => {
                let options = MaterialOptions {
                    color_write: false,
                    polygon_offset: Some((1., 1.)),
                    ..MaterialOptions::with_defines("#define LITE\n#define DEPTH\n")
                };
                let material = self.create_material((WALL_VERT, WALL_FRAG), &Uniforms::new(), &options);
                *self.prepass_material.insert(material)
            }
        };
        let mut nodes = Vec::new();
        for tile in self.tiles.city.values() {
            let Some(wall) = tile.wall.filter(|_| tile.cull_box.is_some() && tile.is_ready && !tile.is_occluded) else { continue };
            let Some(mesh) = self.meshes.get_mut(wall).filter(|mesh| mesh.distance <= self.prepass_distance) else { continue };
            let Some(geometry) = self.store[mesh.node].geometry() else { continue };
            if self.store[geometry].instances.unwrap_or(0) == 0 {
                continue;
            }
            let node = *mesh.prepass.get_or_insert_with(|| self.store.add_node(Node::mesh(geometry, material).fixed()));
            if let Some(origin) = &mesh.origin {
                let node = &mut self.store[node];
                node.matrix_world = node.matrix_world.with_position(origin.vec3());
            }
            nodes.push(node);
        }
        nodes
    }

    /// Узлы вне сетки города, которым есть что рисовать.
    pub(crate) fn extra_nodes(&mut self) -> Vec<NodeKey> {
        let children = self.store[self.extras].children().to_vec();
        let is_drawn = |store: &Store, key: NodeKey| {
            let node = &store[key];
            let is_empty = node.geometry().is_some_and(|geometry| {
                let geometry = &store[geometry];
                geometry.instances == Some(0) || geometry.draw_range.count == 0
            });
            node.is_visible && !is_empty
        };
        let drawn: Vec<NodeKey> = children.into_iter().filter(|&key| is_drawn(&self.store, key)).collect();
        for &key in &drawn {
            self.store.update_world(key, false);
        }
        drawn
    }
}

/// Оставляет видимые квадраты плитки, сливая соседние участки. false: не видно ни одного.
pub(crate) fn cull_blocks(blocks: &Blocks, sides: &Sides, geometry: &mut Geometry) -> bool {
    let half_height = blocks.top / 2. + 1.;
    let is_seen: [bool; 16] = std::array::from_fn(|block| {
        let x = blocks.center[0] - 187.5 + (block % 4) as f64 * 125.;
        let z = -(blocks.center[1] + 187.5 - (block / 4) as f64 * 125.);
        blocks.details[block] > 0 && sides.see_block([x, half_height, z, half_height], 68.)
    });
    geometry.groups.clear();
    for layer in 0..2 {
        for block in 0..16 {
            if !is_seen[block] || usize::from(blocks.details[block]) <= layer {
                continue;
            }
            let (start, end) = (blocks.starts[layer * 17 + block], blocks.starts[layer * 17 + block + 1]);
            if start == end {
                continue;
            }
            match geometry.groups.last_mut() {
                Some(group) if group.start + group.count == start => group.count += end - start,
                _ => geometry.groups.push(Group { start, count: end - start, material: 0 }),
            }
        }
    }
    !geometry.groups.is_empty()
}
