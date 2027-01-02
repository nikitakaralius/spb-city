//! Запись проходов для сверки со старой игрой. Отпечатки снимает `game/tools/post-reference.ts`.

use super::passes::PassMaterial;
use super::*;
use crate::film_look::{FILM_LOOKS, FilmLook};
use crate::time_of_day::{Sky, TimeOfDay};
use gpu::scene::{Sampling, Uniform, UniformValue as Value};
use serde_json::Value as Json;
use shared::digest::{Dice, Digest};
use shared::math::Color;
use std::collections::HashMap;

/// Запись одного прогона: всё, с чем нарисован каждый проход.
pub struct Trace {
    shared: Uniforms,
    digest: Digest,
    draws: usize,
    names: HashMap<TextureKey, usize>,
}

impl std::fmt::Debug for Trace {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "Trace({})", self.draws)
    }
}

impl Trace {
    pub fn new(shared: &Uniforms) -> Self {
        Self { shared: shared.clone(), digest: Digest::new(), draws: 0, names: HashMap::new() }
    }

    fn name(&mut self, key: TextureKey) -> f64 {
        let next = self.names.len();
        *self.names.entry(key).or_insert(next) as f64
    }

    fn note_value(&mut self, value: &Value) {
        match value {
            Value::Number(number) => _ = self.digest.number(*number),
            Value::Vec2(vector) => _ = self.digest.numbers(&vector.to_array()),
            Value::Vec3(vector) => _ = self.digest.numbers(&vector.to_array()),
            Value::Vec4(vector) => _ = self.digest.numbers(&vector.to_array()),
            Value::Vecs4(list) => list.iter().for_each(|vector| _ = self.digest.numbers(&vector.to_array())),
            Value::Mat4(matrix) => _ = self.digest.numbers(&matrix.elements),
            Value::Texture(None) => _ = self.digest.number(-1),
            Value::Texture(Some(key)) => {
                let name = self.name(*key);
                self.digest.number(name);
            }
            other => panic!("такого среди значений обработки нет: {other:?}"),
        }
    }

    pub(super) fn note(&mut self, store: &Store, material: &PassMaterial, target: Option<TargetKey>, is_fresh: bool) {
        self.draws += 1;
        if let Some(target) = target.map(|target| &store[target]) {
            let kind = match target.options().format {
                PixelFormat::Rg11B10F => "small",
                PixelFormat::Rgba16F => "half",
                PixelFormat::Rg16F => "pair",
                _ => "other",
            };
            let is_nearest = target.options().sampling == Sampling::NEAREST;
            let name = self.name(target.color);
            self.digest.text(kind).number(target.width()).number(target.height()).number(u8::from(is_nearest)).number(name);
        } else {
            self.digest.text("screen");
        }
        let paint = &store[material.key];
        self.digest.number(u8::from(is_fresh && target.is_some())).text(paint.vertex()).text(paint.fragment());
        self.digest.number(u8::from(paint.is_transparent));
        let mut values: Vec<(&str, &Uniform)> = material.uniforms.iter().collect();
        values.sort_by_key(|(name, _)| *name);
        for (name, uniform) in values {
            if self.shared.get(name).is_none_or(|shared| !shared.is_same(uniform)) {
                self.digest.text(name);
                self.note_value(&uniform.read());
            }
        }
    }
}

/// Общие значения игры с начальными числами.
fn shared_uniforms() -> Uniforms {
    let list: Json = serde_json::from_str(include_str!("../../../gpu/tests/golden/wgsl.json")).unwrap();
    let mut uniforms = Uniforms::new();
    for field in list["shared"].as_array().unwrap() {
        let count = field[2].as_u64().unwrap() as usize;
        let value: Value = match (field[1].as_str().unwrap(), count) {
            ("vec4f", 1..) => vec![Vec4::ZERO; count].into(),
            ("f32" | "i32", _) => 0.into(),
            ("vec2f", _) => Vec2::ZERO.into(),
            ("vec3f", _) => Vec3::ZERO.into(),
            ("vec4f", _) => Vec4::ZERO.into(),
            ("mat4x4f", _) => Mat4::IDENTITY.into(),
            (other, _) => panic!("неизвестный вид {other}"),
        };
        uniforms.insert(field[0].as_str().unwrap(), Uniform::new(value));
    }
    for name in ["uClA", "uClB", "tDrop"] {
        uniforms.insert(name, Uniform::new(Value::Texture(None)));
    }
    for (name, value) in [("uCa", Value::Vec3(Vec3::ZERO)), ("uCb", Vec3::ZERO.into()), ("uCx", Vec2::ZERO.into()), ("uDrop", 0.into())] {
        if uniforms.get(name).is_none() {
            uniforms.insert(name, Uniform::new(value));
        }
    }
    uniforms
}

fn settings_for(dice: &mut Dice, round: u32) -> PostSettings {
    let mut settings = PostSettings { is_city_graphics: true, ..PostSettings::for_level(round as usize % 4) };
    if round >= 8 {
        settings = PostSettings {
            smoothing: [Smoothing::None, Smoothing::Samples, Smoothing::Temporal][dice.below(3) as usize],
            upscale: dice.between(0.5, 1.),
            sharpness: f64::from(dice.below(2)) * 0.3,
            occlusion: dice.below(3) as u8,
            indirect_light: dice.below(3) as u8,
            shafts: dice.below(3) as u8,
            reflections: dice.below(4) as u8,
            bloom: f64::from(dice.below(3)) * 0.7,
            has_flare: dice.below(2) == 1,
            motion_blur: f64::from(dice.below(2)),
            lens: f64::from(dice.below(3)) * 0.4,
            exposure: dice.between(-2., 2.),
            saturation: if dice.below(2) == 1 { 1. } else { 1.2 },
            contrast: if dice.below(2) == 1 { 1. } else { 0.9 },
            warmth: dice.between(-1., 1.),
            ..settings
        };
    }
    settings.is_middle = dice.below(2) == 1;
    settings
}

fn between3(dice: &mut Dice, ranges: [[f64; 2]; 3]) -> Vec3 {
    ranges.map(|[low, high]| if low == high { low } else { dice.between(low, high) }).into()
}

struct Table {
    renderer: Renderer,
    store: Store,
    screen: ScreenPass,
    shared: Uniforms,
    picture: TextureKey,
}

/// Повторяет один прогон из `post-reference.ts`.
fn play(table: &mut Table, round: u32) -> String {
    let Table { renderer, store, screen, shared, picture } = table;
    let dice = &mut Dice::new(900 + round);
    let mut post = PostPipeline::new(store, shared);
    let settings = settings_for(dice, round);
    let film = FilmLook::of(if dice.below(3) > 0 { 0 } else { dice.below(9) as usize });
    let preset = TimeOfDay::ALL[dice.below(8) as usize].sky();
    let sky = Sky { wetness: f64::from(dice.below(2)) * dice.unit(), ..preset };
    sky.load_colors(shared);
    let sun = between3(dice, [[-1., 1.], [0., 1.], [-1., 1.]]).normalized();
    shared.set("uSun", sun);
    shared.set("uDrop", f64::from(dice.below(2)) * 0.5);
    shared.set("tDrop", Value::Texture((dice.below(2) == 1).then_some(*picture)));

    let tier = dice.below(3) as usize;
    let (width, height) = (200 + dice.below(300), 100 + dice.below(200));
    let is_low = dice.below(5) == 0;
    let scale = if dice.below(2) == 1 { 1. } else { 0.8 };
    post.resize(store, &FrameSize { width, height, tier, is_low, scale }, &settings);
    let count = dice.below(90);
    let lamps: Vec<f32> = (0..count * 5).map(|_| dice.between(-90., 90.) as f32).collect();
    post.set_lamps(&lamps);
    let mut cars: Vec<_> = (0..14)
        .map(|_| {
            let place = between3(dice, [[-50., 50.], [-50., 50.], [0., 3.]]);
            (VehicleTrack::default(), place, f64::from(dice.below(3)) * 0.4)
        })
        .collect();
    let mut walkers: Vec<_> = (0..70).map(|_| (WalkerTrack::default(), between3(dice, [[-50., 50.], [-50., 50.], [0., 0.]]))).collect();
    let (fov, aspect) = (dice.between(40., 80.), dice.between(1., 2.));
    let lens = Lens { fov, aspect, near: 0.2, far: 20000. };

    for _ in 0..6 {
        let turn = Mat4::rotation_y(dice.between(-3., 3.));
        let world = turn.with_position(between3(dice, [[-20., 20.], [1., 9.], [-20., 20.]]));
        let mut view = View::perspective(fov, aspect, lens.near, lens.far, world);
        let still = view.projection;
        post.jitter(&mut view);
        post.trace.digest.numbers(&view.projection.elements);
        post.restore(&mut view);
        post.jitter_mirror(store, &mut view);
        post.trace.digest.numbers(&view.projection.elements);
        post.restore_mirror(&mut view);
        assert_eq!(still, view.projection);
        if dice.below(5) == 0 {
            post.forget_history();
        }
        for (track, place, speed) in &mut cars {
            place.x += *speed * dice.unit();
            place.y -= *speed;
            let heading = dice.between(-3., 3.);
            let size = VehicleBox { half_width: 0.9, half_length: 2.1, height: 1.5 };
            post.track_vehicle(track, *place, heading, size, dice.between(1., 80.));
        }
        for (track, place) in &mut walkers {
            if dice.below(4) > 0 {
                place.x += dice.between(-0.1, 0.1);
            }
            let slot = post.track_walker(track, *place);
            post.trace.digest.number(slot as f64);
        }
        if dice.below(3) > 0 {
            let turn = Mat4::rotation_y(dice.between(-3., 3.));
            let matrix = turn.with_position(between3(dice, [[-9., 9.], [1., 1.], [-9., 9.]]));
            let ball = Vec4::new(1., 2., 3., dice.between(2., 5.));
            post.track_own(ball, &matrix, (dice.below(2) == 1).then(|| Mat4::rotation_x(0.1)));
        }
        let grade = Grade::of_sky(&sky, sun.y, film, *picture, dice.below(3) == 2);
        post.trace.digest.number(exposure_key(&sky, dice.between(0., 200.)));
        post.run(renderer, store, screen, &view, &lens, &settings, &grade);
        let size = shared.get("uRes").unwrap().vec2().to_array();
        post.trace.digest.number(shared.get("uFr").unwrap().number()).numbers(&size);
    }
    renderer.finish();
    format!("{} {}", post.trace.digest.hex(), post.trace.draws)
}

fn reference() -> Json {
    serde_json::from_str(include_str!("trace.json")).unwrap()
}

#[test]
#[cfg(target_arch = "aarch64")]
fn run_every_mix_of_settings_draws_same_passes_as_old_game() {
    // Arrange
    let shared = shared_uniforms();
    let mut renderer = pollster::block_on(Renderer::headless(64, 64, &shared)).expect("видеокарта есть");
    renderer.set_clear_color(Color::BLACK, 1.);
    let mut store = Store::new();
    let screen = ScreenPass::new(&mut store);
    let picture = store.add_texture(Texture::painted(1, 1, vec![255; 4]));
    let mut table = Table { renderer, store, screen, shared, picture };
    let expected: Vec<String> = serde_json::from_value(reference()["rounds"].clone()).unwrap();

    // Act
    let played: Vec<String> = (0..expected.len()).map(|round| play(&mut table, round as u32)).collect();

    // Assert
    assert_eq!(table.renderer.take_errors(), Vec::<String>::new());
    assert_eq!(played, expected);
}

#[test]
fn sky_every_time_of_day_matches_old_game() {
    // Arrange
    let mut digest = Digest::new();

    // Act
    for time in TimeOfDay::ALL {
        let sky = time.sky();
        digest.text(time.key()).text(time.title()).numbers(&[sky.azimuth]).numbers(&[sky.elevation]);
        for color in [sky.sun, sky.zenith, sky.horizon, sky.anti_sun_horizon, sky.glow, sky.ambient_top, sky.ambient_bottom] {
            digest.numbers(&color);
        }
        for number in [sky.night, sky.lit_windows, sky.exposure, sky.exposure_key, sky.clouds, sky.winter, sky.wetness] {
            digest.numbers(&[number]);
        }
        digest.numbers(&sky.highlight_tint).numbers(&sky.shadow_tint).numbers(&[sky.saturation]).numbers(&[sky.autumn]);
    }

    // Assert
    assert_eq!(digest.hex(), reference()["presets"]);
}

#[test]
fn film_every_look_matches_old_game() {
    // Arrange
    let mut digest = Digest::new();

    // Act
    for film in FILM_LOOKS {
        digest.text(film.title).numbers(&film.gain).numbers(&film.lift).numbers(&film.tone);
    }

    // Assert
    assert_eq!(digest.hex(), reference()["films"]);
}
