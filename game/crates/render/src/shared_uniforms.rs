use gpu::scene::{TextureKey, Uniform, Uniforms};
use shared::math::{Mat4, Vec2, Vec3, Vec4};

macro_rules! shared_uniforms {
    ($($(#[$doc:meta])* $field:ident $name:literal = $value:expr;)*) => {
        /// Значения, общие для всех шейдеров игры. В кавычках у каждого его имя в WGSL.
        #[derive(Clone, Debug)]
        pub struct SharedUniforms {
            $($(#[$doc])* #[doc = concat!("`", $name, "`")] pub $field: Uniform,)*
            all: Uniforms,
        }

        impl Default for SharedUniforms {
            fn default() -> Self {
                $(let $field = Uniform::new($value);)*
                let all = Uniforms::new()$(.with_shared($name, &$field))*;
                Self { $($field,)* all }
            }
        }
    };
}

const NO_TEXTURE: Option<TextureKey> = None;

shared_uniforms! {
    /// рисованные фасады
    facades "uFa" = NO_TEXTURE;
    /// направление на солнце
    sun "uSun" = Vec3::ZERO;
    sun_color "uSunC" = Vec3::ZERO;
    ambient_top "uAmbT" = Vec3::ZERO;
    ambient_bottom "uAmbB" = Vec3::ZERO;
    zenith "uZen" = Vec3::ZERO;
    horizon "uHor" = Vec3::ZERO;
    glow "uGlow" = Vec3::ZERO;
    horizon_far "uHr2" = Vec3::ZERO;
    /// освещённость улиц сверху, для отражённого света
    ambient_map "uCt" = NO_TEXTURE;
    /// угол карты, её сторона и можно ли смешивать с прошлой
    ambient_map_place "uCtO" = Vec4::new(0., 0., 1., 0.);
    indirect_light "uGi" = 1.;
    shadow_quality "uShm" = 1.;
    /// глаз прохода
    eye "uCam" = Vec3::ZERO;
    night "uNight" = 0.;
    winter "uWinter" = 0.;
    autumn "uAut" = 0.;
    wet "uWet" = 0.;
    puddles "uPud" = 0.1;
    /// фары машины игрока: место и направление, умноженное на силу
    headlights "uCar" = Vec4::ZERO;
    /// мигалки кортежа: первая и последняя машина
    sirens "uSir" = Vec4::new(0., 1e6, 0., 1e6);
    /// секунды внутри часа
    time "uTime" = 0.;
    water_level "uWl" = -2.2;
    /// салон трамвая, внутри которого не рисуют улицу
    cabin "uCab" = Vec4::ZERO;
    /// ниже какой высоты отсекать, плюс девять; ноль: не отсекать
    clip "uClip" = 0.;
    lit "uLit" = 0.;
    shadow_map_near "uS0" = NO_TEXTURE;
    shadow_map_middle "uS1" = NO_TEXTURE;
    shadow_map_far "uS2" = NO_TEXTURE;
    shadow_near "uM0" = Mat4::IDENTITY;
    shadow_middle "uM1" = Mat4::IDENTITY;
    shadow_far "uM2" = Mat4::IDENTITY;
    /// размер точки карты теней в каждом каскаде, м
    shadow_texel "uTx" = Vec3::ZERO;
    lamps "uLamp" = NO_TEXTURE;
    lamps_place "uLampO" = Vec3::new(0., 0., 1024.);
    lamps_far "uLampF" = NO_TEXTURE;
    firework_color "uFwC" = Vec3::ZERO;
    firework_place "uFwP" = Vec3::new(-330., 130., -600.);
    lamps_far_place "uLampG" = Vec3::new(0., 0., 12288.);
    /// выпеченные узоры материалов, слой на материал
    patterns "uMt" = NO_TEXTURE;
    /// настройка «Материалы»
    patterns_quality "uMq" = 0.;
    to_screen "uVP" = Mat4::IDENTITY;
    from_screen "uIVP" = Mat4::IDENTITY;
    clouds "uCloud" = 0.5;
    /// лёгкая графика
    is_fast "uFast" = 0.;
    /// номер кадра для шума, когда кадры накапливаются
    noise_frame "uFr" = 0.;
    mirror "uRefl" = NO_TEXTURE;
    frame_size "uRes" = Vec2::ZERO;
    is_mirror_on "uRon" = 1.;
    screen_mirrors "uSsr" = 0.;
    /// десять ближних фонарей: x, z, высота, цвет
    nearest_lamps "uLs" = vec![Vec4::new(1e5, 1e5, 5., 0.); 10];
    ground_picture "uRas" = NO_TEXTURE;
    ground_picture_scale "uRasS" = Vec2::ONE;
    /// до какого расстояния загружен город: дальнюю землю внутри не рисуют
    loaded_reach "uHole" = Vec2::new(3000., 0.);
    sea "uSea" = NO_TEXTURE;
    ripples "uRip" = NO_TEXTURE;
    /// размер точки экрана на метре от глаза
    pixel_size "uPx" = 0.001;
    /// сила волн, наводнение, настройка «Волны», есть ли зеркало
    waves "uSt" = Vec4::new(1., 0., 0., 0.);
    clouds_old "uClA" = NO_TEXTURE;
    clouds_new "uClB" = NO_TEXTURE;
    clouds_old_place "uCa" = Vec3::ZERO;
    clouds_new_place "uCb" = Vec3::ZERO;
    clouds_blend "uCx" = Vec2::ZERO;
    weather "uWx" = Vec4::ZERO;
    wind "uWind" = Vec3::ZERO;
    wind_drift "uWsh" = Vec2::ZERO;
    pour "uPour" = 0.;
    snowfall "uSnow" = 0.;
    ground_height "uGy" = 0.;
    /// направление молнии и её вспышка
    lightning "uBolt" = Vec4::new(0., 0., 1., 0.);
    cloud_shadow "uClS" = NO_TEXTURE;
    cloud_shadow_place "uClP" = Vec4::new(0., 0., 1., 0.);
    drops_strength "uDrop" = 0.;
    drops "tDrop" = NO_TEXTURE;
}

impl SharedUniforms {
    /// Набор по именам WGSL: его берёт рендер при открытии и каждый материал.
    pub fn all(&self) -> &Uniforms {
        &self.all
    }

    pub fn shadow_map(&self, cascade: usize) -> &Uniform {
        [&self.shadow_map_near, &self.shadow_map_middle, &self.shadow_map_far][cascade]
    }

    pub fn shadow_matrix(&self, cascade: usize) -> &Uniform {
        [&self.shadow_near, &self.shadow_middle, &self.shadow_far][cascade]
    }
}
