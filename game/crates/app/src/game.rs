use crate::cover::Cover;
use crate::input::InputEvent;
use crate::launch::LaunchOptions;
use crate::pacing::governor::{self, Governor, Host};
use crate::pacing::{FramePacing, PacerState, Scene as PacedScene};
use crate::parts::player::Player;
use crate::platform::{FileAnswer, Files, Platform};
use crate::steps;
use crate::world::{Moment, Request, World};
use canvas::Studio;
use gpu::device::Question;
use gpu::draw::Renderer;
use render::device::Device;
use render::frame::Frame;
use render::patterns::Patterns;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, Setting, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::stage::Stage;
use shared::city::City;
use shared::js;
use shared::motion::PlayerMode;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::Ordering;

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
    pub governor: Governor,
    pacing: FramePacing,
    is_half_rate: bool,
    /// миллисекунды, до которых видеокарта собирала шейдеры
    compiled_at: f64,
    gpu_watch: GpuWatch,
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
        let mut world = World::new(&mut stage, city, Studio::new(), platform, launch, window);
        let frame = Frame::new(&mut stage);
        let post = PostPipeline::new(&mut stage.scene.store, stage.scene.shared.all());
        let place = world.launch.place.unwrap_or_else(Player::usual_place);
        world.player.start(&place, &world.ground);
        if world.launch.is_bridge_raised {
            world.ground.palace_bridge.raise_at_once();
        }
        steps::connect(&mut world, &mut stage);
        let now = world.platform.clock.now();
        let mut game = Self {
            governor: first_governor(&world, &stage, now),
            world,
            stage,
            post,
            frame,
            patterns,
            window,
            pacing: FramePacing::default(),
            is_half_rate: false,
            compiled_at: now,
            gpu_watch: GpuWatch::default(),
            last_frame_at: None,
            wants_exit: false,
            wants_full_screen: false,
        };
        game.resize(window);
        game.with_governor(|governor, host| governor.start(host));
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
        self.pacing.touch(self.world.platform.clock.now());
        steps::handle(&mut self.world, &mut self.stage, event);
    }

    /// Окно спрятали или вернули.
    pub fn sleep(&mut self, is_asleep: bool) {
        self.last_frame_at = None;
        steps::sleep(&mut self.world, is_asleep);
    }

    /// Звать изредка, пока игру спрятали. Иначе новости сервера ждали бы её и вывалились все сразу.
    pub fn listen(&mut self, now: f64) {
        (self.world.moment.now, self.world.moment.seconds) = (now, now / 1000.);
        steps::listen(&mut self.world);
    }

    /// Сколько ещё догружать: плитки, памятники, узоры и шейдеры.
    pub fn left(&mut self) -> usize {
        steps::left(&self.world, &self.stage)
            + self.patterns.left()
            + self.stage.scene.unsent()
            + usize::from(self.stage.renderer.is_busy())
    }

    /// Сколько догружать, пока город нельзя показать.
    pub fn left_to_enter(&mut self) -> usize {
        steps::left_to_enter(&self.world, &self.stage)
            + self.patterns.left()
            + self.stage.scene.unsent()
            + usize::from(self.stage.renderer.is_busy())
    }

    /// Шаг мира и кадр. now: миллисекунды на часах игры. false: рисовать рано, вернуться чуть позже.
    pub fn frame(&mut self, now: f64) -> bool {
        let since = self.last_frame_at.map_or(0., |last| now - last);
        if self.world.platform.is_mobile {
            self.pacing.count_display_rate(now);
        }
        let scene = self.paced_scene();
        if self.last_frame_at.is_some() && self.pacing.is_too_early(now, since, &scene) {
            return false;
        }
        self.last_frame_at = Some(now);
        self.govern(now, since, &scene);
        self.step(now, js::clamp(since / 1000., 0., LONGEST_STEP));
        if self.world.is_veiled {
            self.world.left = self.left_to_enter();
            if self.world.left == 0 && !self.world.holds_veil && !self.probe() {
                self.lift_veil();
            }
        }
        true
    }

    fn paced_scene(&self) -> PacedScene {
        let (World { player, .. }, graphics) = (&self.world, &self.stage.scene.graphics);
        PacedScene {
            frame_limit: graphics.settings[Setting::FrameLimit],
            is_half_rate: self.is_half_rate || graphics.is_weak_and_low(),
            is_open: !self.world.is_veiled && !self.world.view.is_jumping,
            is_map_open: self.world.is_map_open,
            is_on_battery: self.world.platform.is_on_battery.load(Ordering::Relaxed),
            pose: [player.x, player.y, player.eye_height, player.yaw, player.pitch],
        }
    }

    /// Предела кадров нет, город открыт и батарею беречь незачем: кадр можно показывать, не дожидаясь экрана.
    pub fn is_unlimited(&self) -> bool {
        let scene = self.paced_scene();
        scene.frame_limit >= 2. && scene.is_open && !scene.is_half_rate && !scene.is_map_open && !scene.is_on_battery
    }

    /// Регулятор судит о прошлом кадре.
    fn govern(&mut self, now: f64, since: f64, scene: &PacedScene) {
        if self.stage.renderer.is_busy() {
            self.compiled_at = now;
        }
        self.gpu_watch.listen(&mut self.stage.renderer);
        for time in self.gpu_watch.fresh.drain(..) {
            self.governor.answered(time);
        }
        self.governor.is_on_battery = scene.is_on_battery;
        let is_active = scene.is_open && scene.frame_limit > 0. && !scene.is_map_open && !self.pacing.is_idle();
        self.with_governor(|governor, host| governor.step(since, is_active, now, host));
    }

    /// Пока город закрыт и готов, меряет видеокарту. true: открывать ещё рано.
    fn probe(&mut self) -> bool {
        let now = self.world.platform.clock.now();
        self.with_governor(|governor, host| governor.probe(now, host))
    }

    fn with_governor<T>(&mut self, work: impl FnOnce(&mut Governor, &mut dyn Host) -> T) -> T {
        let missing = steps::left(&self.world, &self.stage);
        let Self { governor, world, stage, post, frame, patterns, window, pacing, is_half_rate, compiled_at, .. } = self;
        let mut host = Controls {
            is_compiling: stage.renderer.is_busy(),
            missing,
            patterns_left: patterns.left(),
            is_90_hz: pacing.is_90_hz(),
            compiled_at: *compiled_at,
            world,
            stage,
            post,
            frame,
            window: *window,
            is_half_rate,
        };
        work(governor, &mut host)
    }

    /// Кадр с заданным шагом: у съёмки время идёт ровно, сколько бы кадр ни рисовался.
    pub fn step(&mut self, now: f64, dt: f64) {
        let Self { world, stage, post, frame, patterns, governor, gpu_watch, .. } = self;
        let clock = std::rc::Rc::clone(&world.platform.clock);
        let started = clock.now();
        world.moment = Moment { now, seconds: now / 1000., dt };
        steps::walk(world, stage, dt);
        let graphics = &stage.scene.graphics;
        let is_high = world.player.eye_height > 30.;
        let state = PacerState {
            is_adaptive: graphics.requested == 0 && !world.is_veiled,
            is_heavy_scene: is_high && !matches!(world.player.mode, PlayerMode::Roof | PlayerMode::Top | PlayerMode::Intro),
            is_throttled: graphics.is_weak_and_low() || graphics.care.is_middling,
        };
        world.pacer.step(dt, clock.now(), state);
        patterns.step(stage);
        world.patterns_left = patterns.left();
        steps::before_frame(world, stage, dt);
        if !governor.is_skipping() {
            gpu_watch.begin(&mut stage.renderer);
            if world.cover.keep(stage, world.is_veiled) {
                frame.count = 0;
            }
            let began = clock.now();
            frame.draw(stage, post, world, if dt > 0. { dt } else { 0.016 }, || clock.now());
            world.cover.draw(stage, dt);
            governor.submitted(clock.now() - began);
            gpu_watch.end(&mut stage.renderer);
        }
        steps::after_frame(world, stage, dt);
        if !governor.is_skipping() {
            stage.renderer.finish();
        }
        let ended = clock.now();
        governor.worked(ended - started);
        world.pacer.work(ended - started, ended);
        self.fulfil();
    }

    /// Ответы видеокарты с прошлого вызова: номер нарисованного кадра и миллисекунды. Их же слушает регулятор.
    pub fn gpu_times(&mut self) -> Vec<(u64, f64)> {
        std::mem::take(&mut self.gpu_watch.log)
    }

    /// Записывать ответы видеокарты для замера.
    pub fn log_gpu_times(&mut self) {
        self.gpu_watch.is_logging = true;
    }

    /// Сколько кадров нарисовано.
    pub fn drawn(&self) -> u64 {
        self.gpu_watch.drawn
    }

    /// Сколько нарисованных кадров видеокарта ещё не закончила.
    pub fn unfinished(&mut self) -> usize {
        self.gpu_watch.listen(&mut self.stage.renderer);
        self.gpu_watch.waiting.len()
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
                Request::CrossOver => {
                    crate::parts::battle::cross(&mut self.world, &mut self.stage);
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
        let now = self.world.platform.clock.now();
        if let Some(level) = level {
            self.stage.scene.graphics.settings.reset_for_level(level);
            self.save_settings();
            self.stage.scene.graphics.apply(level, None);
            self.frame.change_quality(&mut self.stage, &mut self.post, self.window.width, self.window.height);
            self.with_governor(|governor, host| governor.reset(now, host));
        }
        self.governor.set_auto(level.is_none(), now);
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
/// Уровень, на котором регулятор остановился в прошлый раз.
const AUTO_LEVEL_KEY: &str = "spbau";

/// Сколько кадров ждут ответа видеокарты. Дальше она, видно, не ответит.
const MOST_QUESTIONS: usize = 60;

/// Спрашивает видеокарту о каждом кадре.
#[derive(Default)]
struct GpuWatch {
    drawn: u64,
    waiting: VecDeque<(u64, Question)>,
    /// ответы, о которых регулятор ещё не знает
    fresh: Vec<f64>,
    is_logging: bool,
    log: Vec<(u64, f64)>,
}

impl GpuWatch {
    fn begin(&mut self, renderer: &mut Renderer) {
        self.drawn += 1;
        if renderer.has_timer() {
            self.waiting.push_back((self.drawn, renderer.begin_time()));
            if self.waiting.len() > MOST_QUESTIONS {
                self.waiting.pop_front();
            }
        }
    }

    fn end(&self, renderer: &mut Renderer) {
        if renderer.has_timer() {
            renderer.end_time();
        }
    }

    fn listen(&mut self, renderer: &mut Renderer) {
        while let Some(&(frame, ref question)) = self.waiting.front() {
            let Some(time) = renderer.time(question) else { break };
            self.waiting.pop_front();
            if time <= 0. {
                continue;
            }
            self.fresh.push(time);
            if self.is_logging {
                self.log.push((frame, time));
            }
        }
    }
}

/// Рычаги регулятора: прямо к сцене и кадру.
struct Controls<'a> {
    world: &'a mut World,
    stage: &'a mut Stage,
    post: &'a mut PostPipeline,
    frame: &'a mut Frame,
    window: WindowSize,
    is_half_rate: &'a mut bool,
    is_compiling: bool,
    missing: usize,
    patterns_left: usize,
    is_90_hz: bool,
    compiled_at: f64,
}

impl Controls<'_> {
    fn fit(&mut self) {
        self.frame.resize(self.stage, self.post, self.window.width, self.window.height);
    }
}

impl Host for Controls<'_> {
    fn level(&self) -> usize {
        self.stage.scene.graphics.requested
    }

    fn pixel_ratio(&self) -> f64 {
        self.window.pixel_ratio
    }

    fn sharpness_of(&self, level: usize) -> f64 {
        self.stage.scene.graphics.settings.preset(Setting::Resolution, level)
    }

    fn is_sharpness_chosen(&self) -> bool {
        self.stage.scene.graphics.settings.is_chosen(Setting::Resolution)
    }

    fn is_weak(&self) -> bool {
        self.stage.scene.graphics.is_weak_and_low()
    }

    fn is_ready(&self) -> bool {
        !self.is_compiling && !self.world.view.is_jumping
    }

    fn is_busy(&self) -> bool {
        !self.is_ready() || self.world.player.mode == PlayerMode::Sub
    }

    fn is_building(&self) -> bool {
        self.missing > 0
    }

    fn is_queued(&self) -> bool {
        self.is_compiling || (self.world.platform.is_mobile && self.level() == 0 && self.patterns_left > 0)
    }

    fn is_loading(&self) -> bool {
        self.missing > 0
    }

    fn is_calm(&self) -> bool {
        self.world.moment.now - self.compiled_at > QUIET
    }

    fn is_90_hz(&self) -> bool {
        self.is_90_hz
    }

    fn set_level(&mut self, level: usize, scale: f64) {
        let World { cover, input, moment, is_veiled, .. } = &mut *self.world;
        // на ходу картинка и так меняется, прикрытие было бы заметнее
        if !*is_veiled && input.is_idle() {
            cover.keep_now(self.stage, Cover::brief(moment.dt));
        }
        self.stage.scene.graphics.apply(level, Some(scale));
        self.frame.change_quality(self.stage, self.post, self.window.width, self.window.height);
    }

    fn set_scale(&mut self, scale: f64) {
        self.stage.scene.graphics.resolution_scale = scale;
        self.fit();
    }

    fn set_economy(&mut self, economy: u8) {
        self.stage.scene.graphics.economy = if self.is_weak() { 2 } else { economy };
        self.fit();
    }

    fn set_half_rate(&mut self, is_half: bool) {
        *self.is_half_rate = is_half;
    }

    /// Стены тут сразу полные: готовить к новому уровню нечего.
    fn prepare(&mut self, _: usize) {}

    fn remember_level(&mut self, level: usize) {
        self.world.platform.storage.set(AUTO_LEVEL_KEY, &level.to_string());
    }
}

/// Столько миллисекунд после сборки шейдеров смена размера картинки ещё заметна.
const QUIET: f64 = 800.;

fn first_governor(world: &World, stage: &Stage, now: f64) -> Governor {
    let (platform, graphics) = (&world.platform, &stage.scene.graphics);
    let setup = governor::Setup {
        is_mobile: platform.is_mobile,
        has_timer: stage.renderer.has_timer(),
        is_auto: graphics.is_auto,
        is_fixed: world.launch.is_quality_fixed,
        is_apple_desktop: graphics.device.is_apple_desktop,
        remembered_level: platform.storage.get(AUTO_LEVEL_KEY).and_then(|level| level.parse().ok()),
        screen_rate: platform.screen_rate,
    };
    Governor::new(setup, now)
}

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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::launch::Command;
    use crate::native::hidden_game;

    fn draw(game: &mut Game, frames: u32) -> Vec<u8> {
        for _ in 0..frames {
            game.step(game.world.moment.now + 16., 0.016);
            game.stage.renderer.wait_pipelines();
        }
        game.stage.renderer.read_frame().expect("кадр нарисован").bytes
    }

    fn brightness(picture: &[u8]) -> f64 {
        picture.iter().map(|&value| f64::from(value)).sum::<f64>() / picture.len() as f64
    }

    #[test]
    fn set_level_by_governor_shows_last_picture_until_new_one_is_ready() {
        // Arrange
        let line = "--mute --seed 1 --quality 0 --at 52,-60 --look 318,0 --time day";
        let command = Command::parse(line.split_whitespace().map(str::to_owned)).expect("строка запуска верная");
        let mut game = hidden_game(&command, (320, 180), false).expect("видеокарта и карта города на месте");
        game.lift_veil();
        let before = brightness(&draw(&mut game, 30));

        // Act
        game.with_governor(|_, host| host.set_level(2, 1.));
        let during = brightness(&draw(&mut game, 1));
        let is_covered = game.world.cover.is_shown();
        draw(&mut game, 30);

        // Assert
        assert!(is_covered && !game.world.cover.is_shown());
        assert!((during - before).abs() < 5., "яркость была {before}, стала {during}");
        assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
    }
}
