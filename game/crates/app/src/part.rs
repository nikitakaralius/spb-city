use crate::game::WindowSize;
use crate::input::InputEvent;
use crate::launch::LaunchOptions;
use crate::platform::Platform;
use crate::world::World;
use canvas::Studio;
use render::camera::Camera;
use render::camera_rig::CameraPose;
use render::frame_view::FrameView;
use render::post::{PostPipeline, WalkerTrack};
use render::stage::Stage;
use shared::city::City;
use shared::math::Vec3;
use shared::random::SeededRandom;
use std::sync::Arc;
use world::office::Office;

/// Из чего часть строится. Других частей ещё нет.
pub struct Setup<'a> {
    pub stage: &'a mut Stage,
    pub city: &'a Arc<City>,
    pub studio: &'a Studio,
    pub platform: &'a Platform,
    /// исполнитель тяжёлой работы
    pub office: &'a Arc<Office>,
    pub launch: &'a LaunchOptions,
    pub window: WindowSize,
    pub random: &'a mut SeededRandom,
}

/// Человек и его место в сцене; ответ: номер его сдвига, 0 у стоящего.
pub type TrackWalker<'a> = &'a mut dyn FnMut(&mut WalkerTrack, Vec3) -> usize;

/// Места кадра, в которые часть может встать. Порядок частей в каждом месте записан в `steps.rs`.
pub trait Part {
    /// Все части построены, можно связать их между собой.
    fn connect(_world: &mut World, _stage: &mut Stage) {}

    /// Событие ввода. true: забрала себе, дальше его не передавать.
    fn handle(_world: &mut World, _stage: &mut Stage, _event: &InputEvent) -> bool {
        false
    }

    /// Двигает игрока.
    fn walk(_world: &mut World, _stage: &mut Stage, _dt: f64) {}

    /// Ставит приехавшее и заказывает новое.
    fn stream(_world: &mut World, _stage: &mut Stage, _dt: f64) {}

    /// Город живёт: до кадра.
    fn live(_world: &mut World, _stage: &mut Stage, _dt: f64) {}

    /// Пишет своё в снимок игрока для этого кадра.
    fn describe(_world: &World, _view: &mut FrameView) {}

    /// Ставит камеру по-своему: салон, самолёт, купол.
    fn place_camera(_world: &mut World, _pose: &mut CameraPose, _dt: f64) {}

    /// Последнее слово об углах камеры: отдача, падение.
    fn adjust_camera(_world: &mut World, _camera: &mut Camera) {}

    /// Кладёт своё в сцену: камера уже стоит.
    fn show(_world: &mut World, _stage: &mut Stage, _view: &FrameView, _camera: &Camera, _dt: f64) {}

    /// Кладёт в сцену людей. `track` отвечает номером сдвига идущего для сглаживания.
    fn show_figures(_world: &mut World, _stage: &mut Stage, _track: TrackWalker<'_>) {}

    /// Перед самой сценой: камера уже дрогнула на долю точки.
    fn show_last(_world: &mut World, _stage: &mut Stage) {}

    /// Под землёй рисует весь кадр. true: нарисовала.
    fn draw_underground(_world: &mut World, _stage: &mut Stage, _post: &mut PostPipeline, _dt: f64) -> bool {
        false
    }

    /// Свой шаг после кадра.
    fn step(_world: &mut World, _stage: &mut Stage, _dt: f64) {}

    /// Рисует поверх готовой картинки.
    fn draw_over(_world: &mut World, _stage: &mut Stage, _dt: f64) {}

    /// Сколько ещё догружать, чтобы вокруг игрока всё было на месте.
    fn left(_world: &World, _stage: &Stage) -> usize {
        0
    }

    /// Сколько догрузить до входа в город: даль может доехать и на ходу.
    fn left_to_enter(world: &World, stage: &Stage) -> usize {
        Self::left(world, stage)
    }

    /// Игрок оказался в новом месте: прежние прохожие и машины здесь ни к чему.
    fn arrive(_world: &mut World, _stage: &mut Stage) {}

    /// Окно спрятали или вернули: замолчать и перестать слать.
    fn sleep(_world: &mut World, _is_asleep: bool) {}
}
