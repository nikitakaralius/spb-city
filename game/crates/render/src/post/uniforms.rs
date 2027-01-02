use gpu::scene::{TextureKey, Uniform, UniformValue, Uniforms};
use shared::math::{Mat4, Vec2, Vec3, Vec4};

/// С этого начинается четвёрка чисел в three.
pub(super) const NOWHERE: Vec4 = Vec4::new(0., 0., 0., 1.);

/// Сколько движущихся машин видит сглаживание.
pub const MOVERS: usize = 10;
/// Сколько идущих людей оно видит: нулевое место пустое.
pub const WALKERS: usize = 64;
/// Сколько ближних фонарей светит в воздухе.
pub const LAMPS: usize = 32;

/// Общие для всех проходов обработки значения шейдеров.
#[derive(Debug)]
pub struct PostUniforms {
    /// под именами из шейдеров
    all: Uniforms,
    pub depth: Uniform,
    pub near_far: Uniform,
    /// половина кадра на единице глубины
    pub half_size: Uniform,
    /// из точки кадра в прошлый кадр
    pub to_previous: Uniform,
    /// то же для своего транспорта игрока
    pub own_to_previous: Uniform,
    pub own_box: Uniform,
    pub from_screen: Uniform,
    pub previous_screen: Uniform,
    pub mover_count: Uniform,
    pub mover_places: Uniform,
    pub mover_sizes: Uniform,
    pub mover_previous: Uniform,
    pub walkers: Uniform,
    pub world_to_eye: Uniform,
    pub eye_to_world: Uniform,
    pub render_size: Uniform,
    pub output_size: Uniform,
    pub jitter: Uniform,
    pub forward: Uniform,
    pub sun_on_screen: Uniform,
    /// куда смотрит камера и на сколько это меняется до края кадра
    pub ray: Uniform,
    pub ray_x: Uniform,
    pub ray_y: Uniform,
    pub shaft_size: Uniform,
    pub shaft_sun: Uniform,
    pub shaft_lamp: Uniform,
    pub lamps: Uniform,
    pub lamp_count: Uniform,
    pub occlusion: Uniform,
    pub occlusion_dot: Uniform,
    pub shafts: Uniform,
    pub reflections: Uniform,
    pub indirect_light: Uniform,
    pub indirect_size: Uniform,
}

impl PostUniforms {
    /// `shared`: общие значения игры, из них берутся солнце, небо и облака.
    pub fn new(shared: &Uniforms) -> Self {
        let mut all = Uniforms::new();
        for (name, source) in [
            ("uFr", "uFr"),
            ("uNight", "uNight"),
            ("uSu", "uSun"),
            ("uClA", "uClA"),
            ("uClB", "uClB"),
            ("uCa", "uCa"),
            ("uCb", "uCb"),
            ("uCx", "uCx"),
            ("uSuC", "uSunC"),
            ("uHr2", "uHr2"),
            ("uHor", "uHor"),
            ("uGlow", "uGlow"),
        ] {
            if let Some(uniform) = shared.get(source) {
                all.insert(name, uniform.clone());
            }
        }
        let mut add = |name: &str, value: UniformValue| {
            let uniform = Uniform::new(value);
            all.insert(name, uniform.clone());
            uniform
        };
        let empty = || UniformValue::Texture(None);
        let slots = |count: usize| vec![NOWHERE; count].into();
        Self {
            depth: add("tD", empty()),
            near_far: add("uNF", Vec2::ZERO.into()),
            half_size: add("uPr", Vec2::ZERO.into()),
            to_previous: add("uPM", Mat4::IDENTITY.into()),
            own_to_previous: add("uPB", Mat4::IDENTITY.into()),
            own_box: add("uBx", NOWHERE.into()),
            from_screen: add("uIV", Mat4::IDENTITY.into()),
            previous_screen: add("uPV", Mat4::IDENTITY.into()),
            mover_count: add("uMn", 0.into()),
            mover_places: add("uMa", slots(MOVERS)),
            mover_sizes: add("uMb", slots(MOVERS)),
            mover_previous: add("uMc", slots(MOVERS)),
            walkers: add("uWk", slots(WALKERS)),
            world_to_eye: add("uVM", Mat4::IDENTITY.into()),
            eye_to_world: add("uIM", Mat4::IDENTITY.into()),
            render_size: add("uRs", NOWHERE.into()),
            output_size: add("uOs", NOWHERE.into()),
            jitter: add("uJ", Vec2::ZERO.into()),
            forward: add("uFd", Vec3::ZERO.into()),
            sun_on_screen: add("uSp", Vec3::ZERO.into()),
            ray: add("uFd3", Vec3::ZERO.into()),
            ray_x: add("uFdx", Vec3::ZERO.into()),
            ray_y: add("uFdy", Vec3::ZERO.into()),
            shaft_size: add("uSz", NOWHERE.into()),
            shaft_sun: add("uSS", Vec3::ZERO.into()),
            shaft_lamp: add("uSN", Vec3::ZERO.into()),
            lamps: add("uLm", slots(LAMPS)),
            lamp_count: add("uLn_", 0.into()),
            occlusion: add("tAO", empty()),
            occlusion_dot: add("uAoP", Vec2::ZERO.into()),
            shafts: add("tSH", empty()),
            reflections: add("tRF", empty()),
            indirect_light: add("tGI", empty()),
            indirect_size: add("uGz", NOWHERE.into()),
            all,
        }
    }

    /// Все значения для материала прохода.
    pub fn all(&self) -> &Uniforms {
        &self.all
    }
}

/// Меняет одну строку в списке векторов.
pub(super) fn set_slot(list: &Uniform, slot: usize, value: Vec4) {
    list.edit(|values| {
        if let UniformValue::Vecs4(values) = values {
            values[slot] = value;
        }
    });
}

/// Ширина, высота и размер одной точки.
pub(super) fn size_and_dot(width: f64, height: f64) -> Vec4 {
    Vec4::new(width, height, 1. / width, 1. / height)
}

pub(super) fn some(texture: TextureKey) -> UniformValue {
    UniformValue::Texture(Some(texture))
}
