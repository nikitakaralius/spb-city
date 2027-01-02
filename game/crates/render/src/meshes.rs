use crate::materials::{DECAL_DEFINE, DEPTH_DEFINE, MaterialOptions, Materials, ShaderText, kept_define};
use crate::pass::PassLook;
use gpu::scene::{Body, GeometryKey, MaterialKey, Node, NodeKey, Store, Uniform, Uniforms};
use gpu::shaders::engine::page::people::shaders::PERSON_VERT;
use gpu::shaders::engine::page::shaders::WALL_VERT;
use gpu::shaders::engine::page::shaders::lite::{BASIC_DECAL_FRAG, LITE_VEHICLE_FRAG};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_VERT, INSTANCED_FRAG, INSTANCED_SIMPLE_FRAG, INSTANCED_VERT};
use gpu::shaders::engine::page::traffic::shaders::CAR_VERT;
use shared::math::length2;
use slotmap::{SlotMap, new_key_type};
use std::collections::VecDeque;
use std::ops::{Index, IndexMut};

new_key_type! {
    /// сетка города
    pub struct MeshKey;
}

/// Своя проверка видимости сетки. Зовётся в каждом проходе до остальных и может заодно собрать экземпляры для него.
pub type Cut = Box<dyn FnMut(&PassLook, &mut Store) -> bool>;

/// Участки индексов грубее полного: мелочь лежит в начале, её пропускают.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawParts {
    pub end: usize,
    /// откуда рисовать на среднем расстоянии
    pub middle_start: usize,
    /// откуда рисовать вдали, в зеркале и в дальних тенях
    pub far_start: usize,
    /// конец для запасного материала; None: до конца сетки
    pub compact_end: Option<usize>,
}

/// Сетка плитки, разложенная по шестнадцати квадратам со стороной 125 м и двум слоям подробности.
#[derive(Clone, Debug, Default)]
pub struct Blocks {
    /// первый индекс каждого квадрата, по 17 чисел на слой
    pub starts: Vec<usize>,
    /// сколько слоёв рисовать в каждом квадрате
    pub details: [u8; 16],
    /// середина плитки на карте
    pub center: [f64; 2],
    pub top: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Caster {
    Still,
    Moving,
    Person,
}

/// Простой материал для слабых телефонов. Заводится, когда понадобился.
#[derive(Debug)]
enum Weak {
    Wanted { vertex: ShaderText, fragment: ShaderText, uniforms: Uniforms, options: MaterialOptions },
    Made(MaterialKey),
}

/// Сетка города и всё, по чему проходы решают, рисовать ли её и чем.
pub struct Mesh {
    pub node: NodeKey,
    pub is_on: bool,
    /// доехала до видеокарты, можно рисовать; сетки с экземплярами не ждут очереди
    pub is_uploaded: bool,
    /// стоит в очереди на загрузку
    pub(crate) is_queued: bool,
    pub main: MaterialKey,
    /// None: тени не отбрасывает
    pub depth: Option<MaterialKey>,
    /// чем рисовать, пока основной собирается
    pub lite: Option<MaterialKey>,
    /// чем рисовать вдали на слабом компьютере
    pub far: Option<MaterialKey>,
    /// запасной: плитка меняет его местами с основным
    pub alternate: Option<MaterialKey>,
    /// основной и запасной сейчас поменяны
    pub is_swapped: bool,
    weak: Option<Weak>,
    /// начало координат сетки в сцене: её `uO`
    pub origin: Option<Uniform>,
    pub sort_rank: f64,
    pub is_reflected: bool,
    /// расстояние до игрока, м
    pub distance: f64,
    /// дальше этого в зеркале не видна
    pub reflection_distance: f64,
    /// в зеркале слабого компьютера только вблизи
    pub skips_far_reflection: bool,
    /// последний каскад теней, в который попадает; -1: ни в один
    pub last_shadow_cascade: Option<i32>,
    pub is_sky: bool,
    /// не отбрасывает тень в этом проходе
    pub is_hidden: bool,
    pub cut: Option<Cut>,
    /// от и до по x, по высоте, по z
    pub bounds: Option<[f64; 6]>,
    pub parts: Option<DrawParts>,
    pub blocks: Option<Blocks>,
    /// несколько памятников в одной сетке: рисует только участки `Geometry::groups`
    pub is_merged: bool,
    pub is_ground: bool,
    /// у неё есть свои уровни подробности: тень от неё неподвижна
    pub has_levels: bool,
    caster: Option<Caster>,
    pub(crate) shadow_part: (u32, u32),
    has_instance_data: bool,
    is_instanced: bool,
    pub(crate) prepass: Option<NodeKey>,
}

impl Mesh {
    /// Сетка сама ездит или поворачивается: её тень рисуют каждый кадр.
    pub fn mark_moving(&mut self) {
        self.caster = Some(Caster::Moving);
    }

    pub(crate) fn is_instanced(&self) -> bool {
        self.is_instanced
    }

    pub(crate) fn has_instance_data(&self) -> bool {
        self.has_instance_data
    }
}

/// Все сетки города. Сетки плиток из общего списка забирают: их обходят вместе с плиткой.
#[derive(Default)]
pub struct Meshes {
    all: SlotMap<MeshKey, Mesh>,
    loose: Vec<MeshKey>,
    /// ждут загрузки в видеокарту
    queue: VecDeque<MeshKey>,
}

impl Index<MeshKey> for Meshes {
    type Output = Mesh;

    fn index(&self, key: MeshKey) -> &Mesh {
        &self.all[key]
    }
}

impl IndexMut<MeshKey> for Meshes {
    fn index_mut(&mut self, key: MeshKey) -> &mut Mesh {
        &mut self.all[key]
    }
}

fn material_rank(materials: &mut Materials, vertex: ShaderText, defines: &str) -> f64 {
    if vertex == WALL_VERT {
        if defines.contains("CORN") { 1. } else { 0. }
    } else if vertex == GENERIC_VERT {
        if defines.contains("WETR") {
            20.
        } else if defines.contains("LM") {
            2.
        } else {
            3.
        }
    } else if vertex == INSTANCED_VERT || vertex == CAR_VERT {
        f64::from(4 + materials.define_id(defines) % 12)
    } else {
        18.
    }
}

impl Meshes {
    /// Добавляет сетку с основным, теневым и простым материалом.
    pub fn add(
        &mut self,
        store: &mut Store,
        materials: &mut Materials,
        geometry: GeometryKey,
        (vertex, fragment): (ShaderText, ShaderText),
        uniforms: &Uniforms,
        options: &MaterialOptions,
    ) -> MeshKey {
        let defines = options.defines.as_str();
        let with = |defines: String| MaterialOptions { defines, ..options.clone() };
        let main = materials.acquire(store, vertex, fragment, uniforms, options);
        // тень рисуют без остальных настроек сетки: смешивание и порядок ей не нужны
        let depth = options.casts_shadow.then(|| {
            let options = MaterialOptions { color_write: false, ..MaterialOptions::with_defines(&format!("{defines}{DEPTH_DEFINE}")) };
            materials.acquire(store, vertex, fragment, uniforms, &options)
        });
        let lite_fragment = materials.lite_for(fragment, defines);
        let lite = match lite_fragment {
            Some(lite) if fragment != INSTANCED_FRAG || vertex == INSTANCED_VERT => {
                Some(materials.acquire(store, vertex, lite, uniforms, &with(kept_define(defines).to_owned())))
            }
            _ if fragment == INSTANCED_FRAG && vertex != INSTANCED_VERT && defines.is_empty() => {
                Some(materials.acquire(store, vertex, INSTANCED_SIMPLE_FRAG, uniforms, options))
            }
            _ => None,
        };
        let weak = if lite_fragment == Some(LITE_VEHICLE_FRAG) {
            Some(Weak::Wanted { vertex, fragment: LITE_VEHICLE_FRAG, uniforms: uniforms.clone(), options: with(String::new()) })
        } else if lite_fragment.is_some() && defines == DECAL_DEFINE {
            Some(Weak::Wanted { vertex, fragment: BASIC_DECAL_FRAG, uniforms: uniforms.clone(), options: options.clone() })
        } else {
            None
        };
        let node = Node::mesh(geometry, main).fixed().with(|node| node.render_order = options.render_order);
        let has_instance_data = store[geometry].get("iA").is_some();
        let key = self.all.insert(Mesh {
            node: store.add_node(node),
            is_on: true,
            is_uploaded: has_instance_data,
            is_queued: true,
            main,
            depth,
            lite,
            far: None,
            alternate: None,
            is_swapped: false,
            weak,
            origin: uniforms.get("uO").cloned(),
            sort_rank: options.render_order * 1e8 + material_rank(materials, vertex, defines) * 1e6,
            is_reflected: options.is_reflected,
            distance: 0.,
            reflection_distance: f64::INFINITY,
            skips_far_reflection: false,
            last_shadow_cascade: None,
            is_sky: false,
            is_hidden: false,
            cut: None,
            bounds: None,
            parts: None,
            blocks: None,
            is_merged: false,
            is_ground: false,
            has_levels: false,
            caster: None,
            shadow_part: (0, 0),
            has_instance_data,
            is_instanced: store[geometry].instances.is_some(),
            prepass: None,
        });
        self.loose.push(key);
        self.queue.push_back(key);
        key
    }

    pub fn get(&self, key: MeshKey) -> Option<&Mesh> {
        self.all.get(key)
    }

    pub fn get_mut(&mut self, key: MeshKey) -> Option<&mut Mesh> {
        self.all.get_mut(key)
    }

    /// Сетки не из плиток, в порядке появления.
    pub fn loose(&self) -> &[MeshKey] {
        &self.loose
    }

    /// Забирает из общего списка всё, что добавили после первых `count`: эти сетки теперь обходит плитка.
    pub fn claim_since(&mut self, count: usize) -> Vec<MeshKey> {
        self.loose.split_off(count.min(self.loose.len()))
    }

    /// Убирает сетку вместе с её геометрией. Буферы, которые общие с другими сетками, остаются.
    pub fn drop(&mut self, store: &mut Store, materials: &mut Materials, key: MeshKey) {
        if let Some(geometry) = self.forget(store, materials, key) {
            store.remove_geometry(geometry);
        }
    }

    /// Убирает сетку, а геометрию отдаёт: она может быть нужна другим.
    pub fn forget(&mut self, store: &mut Store, materials: &mut Materials, key: MeshKey) -> Option<GeometryKey> {
        let mesh = self.all.remove(key)?;
        self.loose.retain(|&known| known != key);
        let weak = match mesh.weak {
            Some(Weak::Made(material)) => Some(material),
            _ => None,
        };
        for material in [Some(mesh.main), mesh.alternate, mesh.far, mesh.depth, mesh.lite, weak].into_iter().flatten() {
            materials.release(store, material);
        }
        if let Some(prepass) = mesh.prepass {
            store.remove_node(prepass);
        }
        store.remove_node(mesh.node)?.geometry()
    }

    /// Сколько сеток ещё не в видеокарте.
    pub(crate) fn queued(&self) -> usize {
        self.queue.len()
    }

    /// Чья очередь грузиться. Убранные сетки из очереди выпадают.
    pub(crate) fn next_queued(&mut self) -> Option<MeshKey> {
        while let Some(&key) = self.queue.front() {
            if self.all.contains_key(key) {
                return Some(key);
            }
            self.queue.pop_front();
        }
        None
    }

    /// Первая в очереди доехала.
    pub(crate) fn finish_queued(&mut self) {
        if let Some(mesh) = self.queue.pop_front().and_then(|key| self.all.get_mut(key)) {
            (mesh.is_uploaded, mesh.is_queued) = (true, false);
        }
    }

    /// Место ждут прямо сейчас: рисовать можно всё, недостающее загрузится во время рисования.
    pub(crate) fn hurry(&mut self) {
        for &key in &self.queue {
            if let Some(mesh) = self.all.get_mut(key) {
                mesh.is_uploaded = true;
            }
        }
    }

    /// Материал, которым сетку рисуют сейчас: слабый телефон берёт простой.
    pub(crate) fn active_material(&mut self, store: &mut Store, materials: &mut Materials, key: MeshKey, is_weak: bool) -> MaterialKey {
        let mesh = &mut self.all[key];
        if !is_weak {
            return mesh.main;
        }
        match &mesh.weak {
            None => mesh.main,
            Some(Weak::Made(material)) => *material,
            Some(Weak::Wanted { vertex, fragment, uniforms, options }) => {
                let material = materials.acquire(store, vertex, fragment, uniforms, options);
                mesh.weak = Some(Weak::Made(material));
                material
            }
        }
    }

    /// Двигается ли то, что отбрасывает тень: такое рисуют в карту теней каждый раз.
    pub(crate) fn is_moving_caster(
        &mut self,
        store: &Store,
        materials: &mut Materials,
        key: MeshKey,
        is_from_tile: bool,
        player: [f64; 2],
    ) -> bool {
        let mesh = &mut self.all[key];
        if is_from_tile || mesh.has_levels || mesh.last_shadow_cascade == Some(2) {
            return false;
        }
        let main = mesh.main;
        let caster = *mesh.caster.get_or_insert_with(|| {
            let vertex = materials.vertex_of(main);
            let is = |materials: &mut Materials, text| vertex == Some(materials.shader_id(text));
            if is(materials, GENERIC_VERT) || is(materials, WALL_VERT) {
                Caster::Still
            } else if is(materials, PERSON_VERT) {
                Caster::Person
            } else {
                Caster::Moving
            }
        });
        match caster {
            Caster::Still => false,
            Caster::Moving => true,
            Caster::Person => store[mesh.node]
                .geometry()
                .and_then(|geometry| store[geometry].sphere)
                .is_some_and(|sphere| length2(sphere.center.x - player[0], sphere.center.z + player[1]) - sphere.radius < 16.),
        }
    }

    pub(crate) fn sort_rank(&self, key: MeshKey) -> f64 {
        self.all[key].sort_rank
    }

    /// Список материалов узла: один рисует сетку целиком, два одинаковых рисуют только её участки.
    pub(crate) fn set_material(&self, store: &mut Store, key: MeshKey, material: MaterialKey, has_parts: bool) {
        if let Body::Mesh { materials, .. } = &mut store[self.all[key].node].body {
            materials.clear();
            materials.resize(if has_parts { 2 } else { 1 }, material);
        }
    }
}

#[cfg(test)]
mod tests;
