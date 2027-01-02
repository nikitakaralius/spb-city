use crate::time_of_day::{Sky, TimeOfDay};

/// Как игрок двигается по городу.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlayerMode {
    /// заставка
    #[default]
    Intro,
    Walk,
    Fly,
    Boat,
    Car,
    Tram,
    Top,
    Roof,
    Metro,
    Plane,
    Glide,
}

/// Всё, что кадр знает об игре: снимок на начало кадра. Координаты карты: x на восток, y на север.
#[derive(Clone, Copy, Debug)]
pub struct FrameView {
    pub mode: PlayerMode,
    pub x: f64,
    pub y: f64,
    /// высота земли под игроком
    pub ground: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    /// наклон головы от шагов
    pub pitch_offset: f64,
    /// сила тряски в этом кадре
    pub shake: f64,
    /// высота глаз и высота камеры: она отстаёт на ступеньках
    pub eye_height: f64,
    pub camera_height: f64,
    /// куда повёрнут катер; None: туда же, куда игрок
    pub boat_yaw: Option<f64>,
    /// место, скорость и поворот машины игрока
    pub car: [f64; 2],
    pub car_speed: f64,
    pub car_turn: f64,
    /// скорость и снижение параплана
    pub glider_speed: f64,
    pub glider_sink: f64,
    /// высота камеры и расстояние от неё до самолёта
    pub ride_height: f64,
    pub ride_distance: f64,
    /// ждём, пока построится новое место
    pub is_jumping: bool,
    /// экран закрыт заставкой: сетки грузим все сразу
    pub is_veiled: bool,
    pub water_level: f64,
    /// вода есть в плитках вокруг
    pub is_water_near: bool,
    pub sky: Sky,
    /// к какому небу идёт смена: его направление на солнце, в градусах
    pub target_azimuth: f64,
    /// раз во сколько кадров обновлять тяжёлое
    pub frame_divisor: u32,
    /// в этом кадре уже есть тяжёлая работа
    pub has_heavy_job: bool,
    /// секунды внутри часа: по ним идут волны и всё, что качается
    pub clock: f64,
}

impl Default for FrameView {
    fn default() -> Self {
        let sky = TimeOfDay::Day.sky();
        Self {
            mode: PlayerMode::Intro,
            x: 0.,
            y: 0.,
            ground: 0.,
            yaw: 0.,
            pitch: 0.,
            roll: 0.,
            pitch_offset: 0.,
            shake: 0.,
            eye_height: 1.7,
            camera_height: 1.7,
            boat_yaw: None,
            car: [0.; 2],
            car_speed: 0.,
            car_turn: 0.,
            glider_speed: 0.,
            glider_sink: 0.,
            ride_height: 0.,
            ride_distance: 0.,
            is_jumping: false,
            is_veiled: false,
            water_level: -2.2,
            is_water_near: false,
            sky,
            target_azimuth: sky.azimuth,
            frame_divisor: 1,
            has_heavy_job: false,
            clock: 0.,
        }
    }
}
