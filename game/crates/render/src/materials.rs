use crate::device::Device;
use crate::quality::Graphics;
use gpu::CompareFunction;
use gpu::scene::{Blending, Material, MaterialKey, Side, StandIn, Store, Uniforms};
use gpu::shaders::engine::page::people::crowd::create_crowd::shaders::CROWD_FRAG;
use gpu::shaders::engine::page::people::shaders::PERSON_FRAG;
use gpu::shaders::engine::page::props::shaders::TREE_FRAG;
use gpu::shaders::engine::page::shaders::common::{COMMON_LIB, COMMON_UNIFORMS};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, INSTANCED_FRAG};
use gpu::shaders::engine::page::shaders::{WALL_FRAG, lite};
use slotmap::SecondaryMap;
use std::collections::HashMap;
use std::rc::Rc;

/// Текст шейдера. Собранный кодом один раз за игру превращают в вечный через `String::leak`.
pub type ShaderText = &'static str;

pub const DEPTH_DEFINE: &str = "#define DEPTH\n";
pub const LITE_DEFINE: &str = "#define LITE\n";
pub const WET_GROUND_DEFINE: &str = "#define LITE\n#define WETR\n";
pub const DECAL_DEFINE: &str = "#define DECAL\n";
/// Отражение уже отрезано косой плоскостью.
const NO_CLIP_DEFINE: &str = "#define NO_CLIP\n";
const SIMPLE_SHADOW_DEFINE: &str = "#define S1\n";

/// Настройки материала и сетки с ним. Всё, чего не указали, как у обычной непрозрачной поверхности.
#[derive(Clone, Debug)]
pub struct MaterialOptions {
    /// строки `#define` перед шейдером
    pub defines: String,
    pub is_transparent: bool,
    pub blending: Blending,
    pub is_premultiplied: bool,
    pub depth_test: bool,
    pub depth_write: bool,
    pub depth_compare: CompareFunction,
    pub color_write: bool,
    pub alpha_to_coverage: bool,
    pub side: Side,
    /// наклон и сдвиг глубины
    pub polygon_offset: Option<(f32, f32)>,
    pub casts_shadow: bool,
    pub render_order: f64,
    /// видна в зеркале воды и луж
    pub is_reflected: bool,
}

impl Default for MaterialOptions {
    fn default() -> Self {
        Self {
            defines: String::new(),
            is_transparent: false,
            blending: Blending::Normal,
            is_premultiplied: false,
            depth_test: true,
            depth_write: true,
            depth_compare: CompareFunction::LessEqual,
            color_write: true,
            alpha_to_coverage: false,
            side: Side::Double,
            polygon_offset: None,
            casts_shadow: true,
            render_order: 0.,
            is_reflected: true,
        }
    }
}

impl MaterialOptions {
    pub fn with_defines(defines: &str) -> Self {
        Self { defines: defines.to_owned(), ..Self::default() }
    }
}

/// Номера текстов шейдеров по порядку появления.
#[derive(Debug, Default)]
struct ShaderBook {
    /// вечный текст узнаём по месту в памяти, не читая
    by_place: HashMap<(usize, usize), u32>,
    by_text: HashMap<ShaderText, u32>,
}

impl ShaderBook {
    fn id_of(&mut self, text: ShaderText) -> u32 {
        let place = (text.as_ptr() as usize, text.len());
        if let Some(&id) = self.by_place.get(&place) {
            return id;
        }
        let next = self.by_text.len() as u32 + 1;
        let id = *self.by_text.entry(text).or_insert(next);
        self.by_place.insert(place, id);
        id
    }
}

/// Пара шейдеров с признаками.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Recipe {
    vertex: u32,
    fragment: u32,
    defines: String,
}

/// По чему материалы считаются одинаковыми; свои значения сравниваются отдельно.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Kind {
    recipe: Recipe,
    is_transparent: bool,
    depth_write: bool,
    depth_compare: CompareFunction,
}

/// Общий материал и кто им пользуется.
#[derive(Debug)]
struct Shared {
    kind: Kind,
    own: Uniforms,
    users: u32,
    texts: (ShaderText, ShaderText),
    /// признаки, с которыми он собран сейчас
    defines: String,
    has_simple_shadows: bool,
    /// прежний вид: им рисуют, пока новый собирается в фоне
    previous: Option<MaterialKey>,
}

/// Материалы города: собирает тексты шейдеров и держит один материал на все одинаковые сетки.
#[derive(Debug)]
pub struct Materials {
    shaders: ShaderBook,
    define_ids: HashMap<String, u32>,
    texts: HashMap<(Recipe, bool), (Rc<str>, Rc<str>)>,
    uniforms: Uniforms,
    kinds: HashMap<Kind, Vec<MaterialKey>>,
    shared: SecondaryMap<MaterialKey, Shared>,
    /// признаки, которые вместо запрошенных получают новые материалы
    replaced: HashMap<Recipe, String>,
    /// простые шейдеры для телефонов
    lites: Option<HashMap<u32, ShaderText>>,
    has_simple_shadows: bool,
    is_apple_desktop: bool,
}

fn is_same_set(one: &Uniforms, other: &Uniforms) -> bool {
    one.iter().count() == other.iter().count() && one.iter().zip(other.iter()).all(|((a, x), (b, y))| a == b && x.is_same(y))
}

impl Materials {
    /// uniforms: общие значения, их получает каждый материал.
    pub fn new(uniforms: &Uniforms, graphics: &Graphics) -> Self {
        let Device { is_mobile, is_apple_desktop, .. } = graphics.device;
        let mut materials = Self {
            shaders: ShaderBook::default(),
            define_ids: HashMap::new(),
            texts: HashMap::new(),
            uniforms: uniforms.clone(),
            kinds: HashMap::new(),
            shared: SecondaryMap::new(),
            replaced: HashMap::new(),
            lites: is_mobile.then(HashMap::new),
            has_simple_shadows: graphics.has_simple_shadows(),
            is_apple_desktop,
        };
        for (full, lite) in [
            (GENERIC_FRAG, lite::LITE_GENERIC_FRAG),
            (INSTANCED_FRAG, lite::LITE_INSTANCED_FRAG),
            (CROWD_FRAG, lite::LITE_PEOPLE_FRAG),
            (TREE_FRAG, lite::LITE_FOLIAGE_FRAG),
            (PERSON_FRAG, lite::LITE_ATLAS_FRAG),
        ] {
            materials.add_lite(full, lite);
        }
        materials
    }

    /// Простой шейдер для телефона. Машины и вода называют свои сами: их полные шейдеры собирает код.
    pub fn add_lite(&mut self, full: ShaderText, lite: ShaderText) {
        let id = self.shader_id(full);
        if let Some(lites) = &mut self.lites {
            lites.insert(id, lite);
        }
    }

    pub fn shader_id(&mut self, text: ShaderText) -> u32 {
        self.shaders.id_of(text)
    }

    pub(crate) fn define_id(&mut self, defines: &str) -> u32 {
        let next = self.define_ids.len() as u32 + 1;
        *self.define_ids.entry(defines.to_owned()).or_insert(next)
    }

    fn recipe(&mut self, vertex: ShaderText, fragment: ShaderText, defines: &str) -> Recipe {
        Recipe { vertex: self.shader_id(vertex), fragment: self.shader_id(fragment), defines: defines.to_owned() }
    }

    /// Полные тексты обоих шейдеров: признаки, общие значения, общие функции и сам шейдер.
    fn compose(&mut self, (vertex, fragment): (ShaderText, ShaderText), defines: &str) -> (Rc<str>, Rc<str>) {
        let key = (self.recipe(vertex, fragment, defines), self.has_simple_shadows);
        let simple = if self.has_simple_shadows { SIMPLE_SHADOW_DEFINE } else { "" };
        let clip = if self.is_apple_desktop { NO_CLIP_DEFINE } else { "" };
        let made = self.texts.entry(key).or_insert_with(|| {
            let vertex = [defines, COMMON_UNIFORMS, vertex].concat();
            let fragment = [simple, defines, clip, COMMON_UNIFORMS, COMMON_LIB, fragment].concat();
            (vertex.into(), fragment.into())
        });
        made.clone()
    }

    /// Отдельный материал из пары шейдеров игры с общими значениями.
    pub fn create(
        &mut self,
        store: &mut Store,
        vertex: ShaderText,
        fragment: ShaderText,
        own: &Uniforms,
        options: &MaterialOptions,
    ) -> MaterialKey {
        let recipe = self.recipe(vertex, fragment, &options.defines);
        let defines = self.replaced.get(&recipe).unwrap_or(&recipe.defines).clone();
        let texts = self.compose((vertex, fragment), &defines);
        let mut uniforms = self.uniforms.clone();
        uniforms.extend(own);
        store.add_material(Material::new(texts.0, texts.1).with_uniforms(uniforms).with(|material| {
            material.is_transparent = options.is_transparent;
            material.blending = options.blending;
            material.is_premultiplied = options.is_premultiplied;
            material.depth_test = options.depth_test;
            material.depth_write = options.depth_write;
            material.depth_compare = options.depth_compare;
            material.color_write = options.color_write;
            material.alpha_to_coverage = options.alpha_to_coverage;
            material.side = options.side;
            material.polygon_offset = options.polygon_offset;
        }))
    }

    /// Общий материал: у сеток с теми же шейдерами и теми же значениями он один. `uO` не в счёт: начало координат сетки едет в её месте.
    pub fn acquire(
        &mut self,
        store: &mut Store,
        vertex: ShaderText,
        fragment: ShaderText,
        uniforms: &Uniforms,
        options: &MaterialOptions,
    ) -> MaterialKey {
        let own =
            uniforms.iter().filter(|(name, _)| *name != "uO").fold(Uniforms::new(), |own, (name, value)| own.with_shared(name, value));
        let kind = Kind {
            recipe: self.recipe(vertex, fragment, &options.defines),
            is_transparent: options.is_transparent,
            depth_write: options.depth_write,
            depth_compare: options.depth_compare,
        };
        let known = self.kinds.get(&kind).and_then(|keys| keys.iter().find(|&&key| is_same_set(&self.shared[key].own, &own)));
        if let Some(&key) = known {
            self.shared[key].users += 1;
            return key;
        }
        let key = self.create(store, vertex, fragment, &own, options);
        self.kinds.entry(kind.clone()).or_default().push(key);
        let defines = self.replaced.get(&kind.recipe).unwrap_or(&options.defines).clone();
        let has_simple_shadows = self.has_simple_shadows;
        self.shared.insert(key, Shared { kind, own, users: 1, texts: (vertex, fragment), defines, has_simple_shadows, previous: None });
        key
    }

    /// Материалом пользуется на одну сетку меньше; без пользователей он удаляется.
    pub fn release(&mut self, store: &mut Store, key: MaterialKey) {
        let Some(shared) = self.shared.get_mut(key) else { return };
        shared.users -= 1;
        if shared.users > 0 {
            return;
        }
        let Some(Shared { kind, previous, .. }) = self.shared.remove(key) else { return };
        if let Some(keys) = self.kinds.get_mut(&kind) {
            keys.retain(|&known| known != key);
            if keys.is_empty() {
                self.kinds.remove(&kind);
            }
        }
        store.remove_material(key);
        if let Some(previous) = previous {
            store.remove_material(previous);
        }
    }

    /// Сколько разных общих материалов.
    pub fn count(&self) -> usize {
        self.shared.len()
    }

    pub(crate) fn vertex_of(&self, key: MaterialKey) -> Option<u32> {
        self.shared.get(key).map(|shared| shared.kind.recipe.vertex)
    }

    /// Чем рисовать, пока сам материал собирается в фоне.
    pub(crate) fn stand_in(&self, main: MaterialKey, lite: Option<MaterialKey>) -> Option<StandIn> {
        let previous = self.shared.get(main).and_then(|shared| shared.previous);
        previous.or(lite).map(|lite| StandIn { main, lite })
    }

    /// Простой шейдер вместо полного; None: простого нет или с такими признаками он не нужен.
    pub(crate) fn lite_for(&mut self, fragment: ShaderText, defines: &str) -> Option<ShaderText> {
        let id = self.shader_id(fragment);
        let lites = self.lites.as_ref()?;
        if ["DEPTH", "WETR", "BAKE", "CORN", "LM", "AIR"].iter().any(|word| defines.contains(word)) {
            return None;
        }
        if defines.contains("DECAL") {
            return (fragment == GENERIC_FRAG).then_some(lite::BASIC_DECAL_FRAG);
        }
        if fragment == WALL_FRAG { None } else { lites.get(&id).copied() }
    }

    /// Ставит материалу другие признаки. Ключ прежний, старый вид рисуется, пока новый не соберётся.
    fn rebuild(&mut self, store: &mut Store, key: MaterialKey, defines: &str) {
        let texts = self.shared[key].texts;
        let (vertex, fragment) = self.compose(texts, defines);
        let old = &store[key];
        let previous = Material::new(Rc::clone(old.vertex()), Rc::clone(old.fragment())).with_uniforms(old.uniforms.clone()).with(|copy| {
            copy.blending = old.blending;
            copy.is_transparent = old.is_transparent;
            copy.is_premultiplied = old.is_premultiplied;
            (copy.depth_test, copy.depth_write, copy.depth_compare) = (old.depth_test, old.depth_write, old.depth_compare);
            (copy.color_write, copy.alpha_to_coverage) = (old.color_write, old.alpha_to_coverage);
            (copy.side, copy.polygon_offset) = (old.side, old.polygon_offset);
        });
        let previous = store.add_material(previous);
        store[key].set_shaders(vertex, fragment);
        let shared = &mut self.shared[key];
        shared.defines = defines.to_owned();
        shared.has_simple_shadows = self.has_simple_shadows;
        if let Some(older) = shared.previous.replace(previous) {
            store.remove_material(older);
        }
    }

    /// Меняет признаки у всех материалов пары шейдеров, и живых, и будущих.
    pub fn swap_defines(&mut self, store: &mut Store, vertex: ShaderText, fragment: ShaderText, from: &str, to: &str) {
        let recipe = self.recipe(vertex, fragment, from);
        let same: Vec<MaterialKey> = self.shared.iter().filter(|(_, shared)| shared.kind.recipe == recipe).map(|(key, _)| key).collect();
        self.replaced.insert(recipe, to.to_owned());
        for key in same {
            self.rebuild(store, key, to);
        }
    }

    /// Простые тени у новых материалов. Выключили: живые тоже переходят на полные.
    pub fn set_simple_shadows(&mut self, store: &mut Store, is_simple: bool) {
        self.has_simple_shadows = is_simple;
        if is_simple {
            return;
        }
        let simple: Vec<MaterialKey> = self.shared.iter().filter(|(_, shared)| shared.has_simple_shadows).map(|(key, _)| key).collect();
        for key in simple {
            let defines = self.shared[key].defines.clone();
            self.rebuild(store, key, &defines);
        }
    }
}

/// Признак, который простой шейдер обязан сохранить.
pub(crate) fn kept_define(defines: &str) -> &'static str {
    let known = ["#define LM\n", "#define DECAL\n", "#define CORN\n", "#define AIR\n"];
    let first = known.iter().filter_map(|define| Some((defines.find(define)?, *define))).min();
    first.map_or("", |(_, define)| define)
}
