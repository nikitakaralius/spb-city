use crate::input::InputEvent;
use crate::launch::LaunchOptions;
use crate::pacing::PacerState;
use crate::parts::player::Player;
use crate::platform::{FileAnswer, Files, Platform};
use crate::steps;
use crate::world::{Moment, Request, World};
use canvas::Studio;
use gpu::draw::Renderer;
use render::device::Device;
use render::frame::Frame;
use render::patterns::Patterns;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::stage::Stage;
use shared::city::City;
use shared::js;
use shared::motion::PlayerMode;
use std::sync::Arc;

/// Самый длинный шаг кадра, секунды: после заминки мир не прыгает.
const LONGEST_STEP: f64 = 0.05;

/// Размер окна.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowSize {
    /// в точках окна, как в странице
    pub width: f64,
    pub height: f64,
    /// точек экрана на точку окна
    pub pixel_ratio: f64,
}

impl WindowSize {
    pub fn in_pixels(&self) -> (u32, u32) {
        let whole = |size: f64| js::round(size * self.pixel_ratio).max(1.) as u32;
        (whole(self.width), whole(self.height))
    }
}

/// Карта города: файлы едут, пока не приедут все.
pub fn open_city(files: &dyn Files) -> Result<Option<Arc<City>>, String> {
    let answers = ["data/city.bin", "data/roads/routes.json"].map(|path| (path, files.read(path)));
    let mut ready = vec![];
    for (path, answer) in answers {
        match answer {
            FileAnswer::Waiting => return Ok(None),
            FileAnswer::Failed(reason) => return Err(format!("{path}: {reason}")),
            FileAnswer::Ready(bytes) => ready.push(bytes),
        }
    }
    let city = City::open(&ready[0], &ready[1]).map_err(|error| format!("карта города не разобралась: {error:?}"))?;
    Ok(Some(Arc::new(city)))
}

/// Вся игра: мир, сцена и кадр. Окно и страница зовут `handle`, `resize` и `frame`.
pub struct Game {
    pub world: World,
    pub stage: Stage,
    pub post: PostPipeline,
    pub frame: Frame,
    patterns: Patterns,
    window: WindowSize,
    last_frame_at: Option<f64>,
    wants_exit: bool,
    wants_full_screen: bool,
}

impl Game {
    /// shared: те же общие значения, с которыми открыли видеокарту.
    pub fn new(
        renderer: Renderer,
        shared: SharedUniforms,
        city: Arc<City>,
        platform: Platform,
        launch: LaunchOptions,
        window: WindowSize,
    ) -> Self {
        let device = Device::recognize(renderer.gpu_name(), platform.is_mobile);
        let graphics = first_graphics(device, &platform, &launch, window.pixel_ratio);
        let mut stage = Stage::new(renderer, Scene::new(shared, graphics, Some(Arc::clone(&city))));
        let patterns = Patterns::new(&mut stage.scene);
        let mut world = World::new(&mut stage, city, Studio::new(), platform, launch);
        let frame = Frame::new(&mut stage);
        let post = PostPipeline::new(&mut stage.scene.store, stage.scene.shared.all());
        let place = world.launch.place.unwrap_or_else(Player::usual_place);
        world.player.start(&place, &world.ground);
        steps::connect(&mut world, &mut stage);
        let mut game =
            Self { world, stage, post, frame, patterns, window, last_frame_at: None, wants_exit: false, wants_full_screen: false };
        game.resize(window);
        game
    }

    pub fn window(&self) -> WindowSize {
        self.window
    }

    /// Окно сменило размер или плотность точек.
    pub fn resize(&mut self, window: WindowSize) {
        self.window = window;
        self.world.window = window;
        self.stage.scene.graphics.settings.pixel_ratio = window.pixel_ratio;
        let (width, height) = window.in_pixels();
        self.stage.renderer.set_window_size(width, height);
        self.fit_picture();
    }

    fn fit_picture(&mut self) {
        self.frame.resize(&mut self.stage, &mut self.post, self.window.width, self.window.height);
    }

    pub fn handle(&mut self, event: &InputEvent) {
        steps::handle(&mut self.world, &mut self.stage, event);
    }

    /// Окно спрятали или вернули.
    pub fn sleep(&mut self, is_asleep: bool) {
        self.last_frame_at = None;
        steps::sleep(&mut self.world, is_asleep);
    }

    /// Сколько ещё догружать: плитки, памятники, узоры и шейдеры.
    pub fn left(&mut self) -> usize {
        steps::left(&self.world, &self.stage) + self.patterns.left() + usize::from(self.stage.renderer.is_busy())
    }

    /// Шаг мира и кадр. now: миллисекунды на часах игры.
    pub fn frame(&mut self, now: f64) {
        let dt = self.last_frame_at.map_or(0., |last| js::clamp((now - last) / 1000., 0., LONGEST_STEP));
        self.last_frame_at = Some(now);
        self.step(now, dt);
    }

    /// Кадр с заданным шагом: у съёмки время идёт ровно, сколько бы кадр ни рисовался.
    pub fn step(&mut self, now: f64, dt: f64) {
        let Self { world, stage, post, frame, patterns, .. } = self;
        world.moment = Moment { now, seconds: now / 1000., dt };
        let graphics = &stage.scene.graphics;
        let is_high = world.player.eye_height > 30.;
        world.pacer.step(
            dt,
            now,
            PacerState {
                is_adaptive: graphics.requested == 0 && !world.is_veiled,
                is_heavy_scene: is_high && !matches!(world.player.mode, PlayerMode::Roof | PlayerMode::Top | PlayerMode::Intro),
                is_throttled: graphics.is_weak_and_low() || graphics.care.is_middling,
            },
        );
        patterns.step(stage);
        world.patterns_left = patterns.left();
        steps::before_frame(world, stage, dt);
        let clock = std::rc::Rc::clone(&world.platform.clock);
        frame.draw(stage, post, world, if dt > 0. { dt } else { 0.016 }, || clock.now());
        steps::after_frame(world, stage, dt);
        stage.renderer.finish();
        let work = self.world.platform.clock.now() - now;
        self.world.pacer.work(work, now);
        self.fulfil();
    }

    /// Открывает город: дальше сетки грузятся порциями, а улицы живут.
    pub fn lift_veil(&mut self) {
        if std::mem::take(&mut self.world.is_veiled) {
            self.stage.scene.graphics.care.is_playing = true;
            self.world.pacer.refresh();
            self.start_over();
        }
    }

    /// Тени, сглаживание и экспозиция забывают прошлое.
    pub fn start_over(&mut self) {
        self.frame.count = 0;
        self.frame.fov = Default::default();
    }

    fn fulfil(&mut self) {
        for request in self.world.take_requests() {
            let level = self.stage.scene.graphics.requested;
            match request {
                Request::Quality(level) => self.choose_quality(level),
                Request::Setting(setting, value) => {
                    self.stage.scene.graphics.settings.choose(setting, value, level);
                    self.settings_changed();
                }
                Request::ResetSetting(setting) => {
                    self.stage.scene.graphics.settings.reset(setting, level);
                    self.settings_changed();
                }
                Request::ResetSettings => {
                    self.stage.scene.graphics.settings.reset_all(level);
                    self.settings_changed();
                }
                Request::Arrived => {
                    self.world.pacer.refresh();
                    steps::arrive(&mut self.world, &mut self.stage);
                    self.start_over();
                }
                Request::FullScreen => self.wants_full_screen = true,
                Request::Exit => self.wants_exit = true,
            }
        }
    }

    fn choose_quality(&mut self, level: Option<usize>) {
        let storage = &self.world.platform.storage;
        match level {
            Some(level) => storage.set(QUALITY_KEY, &level.to_string()),
            None => storage.remove(QUALITY_KEY),
        }
        self.stage.scene.graphics.is_auto = level.is_none();
        if let Some(level) = level {
            self.stage.scene.graphics.settings.reset_for_level(level);
            self.save_settings();
            self.apply_quality(level, None);
        }
    }

    /// Меняет уровень, не трогая выбор игрока.
    pub fn apply_quality(&mut self, level: usize, resolution_scale: Option<f64>) {
        self.stage.scene.graphics.apply(level, resolution_scale);
        self.frame.change_quality(&mut self.stage, &mut self.post, self.window.width, self.window.height);
    }

    fn settings_changed(&mut self) {
        self.save_settings();
        self.frame.count = 0;
        self.fit_picture();
    }

    fn save_settings(&self) {
        let chosen: serde_json::Map<_, _> =
            self.stage.scene.graphics.settings.chosen().map(|(key, value)| (key.to_owned(), value.into())).collect();
        let storage = &self.world.platform.storage;
        if chosen.is_empty() {
            storage.remove(SETTINGS_KEY);
        } else {
            storage.set(SETTINGS_KEY, &serde_json::Value::Object(chosen).to_string());
        }
    }

    pub fn take_exit(&mut self) -> bool {
        std::mem::take(&mut self.wants_exit)
    }

    pub fn take_full_screen(&mut self) -> bool {
        std::mem::take(&mut self.wants_full_screen)
    }
}

/// Выбранный уровень, пусто: подбирает игра.
const QUALITY_KEY: &str = "spbgr";
/// Настройки графики поверх уровня.
const SETTINGS_KEY: &str = "spbgs";

fn first_graphics(device: Device, platform: &Platform, launch: &LaunchOptions, pixel_ratio: f64) -> Graphics {
    let storage = &platform.storage;
    let saved = storage.get(QUALITY_KEY).and_then(|level| level.parse().ok()).filter(|level| *level < render::settings::LEVELS);
    let asked = launch.quality.or(saved);
    let level = asked.unwrap_or(0);
    let home = SettingsHome { is_mobile: platform.is_mobile, has_full_effects: launch.has_full_effects, pixel_ratio };
    let mut settings = GraphicsSettings::new(home, level);
    let remembered = storage.get(SETTINGS_KEY).map(|text| crate::launch::settings_from(&text)).unwrap_or_default();
    let chosen = if launch.settings.is_empty() { &remembered } else { &launch.settings };
    settings.restore(chosen.iter().map(|(key, value)| (key.as_str(), *value)), level);
    let mut graphics = Graphics::new(device, Care::new(0), settings, level);
    graphics.is_auto = asked.is_none() && !launch.is_quality_fixed;
    graphics
}
