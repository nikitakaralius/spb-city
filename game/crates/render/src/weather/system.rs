use super::clouds::{Clouds, offset_of};
use super::lightning::light_by_flash;
use super::lite_clouds::LiteClouds;
use super::materials::WeatherMaterials;
use super::precipitation::{Precipitation, SkyMood};
use super::volume_clouds::{CloudMood, SkyState, VolumeClouds};
use crate::sky::{WeatherKind, sky_under_weather};
use crate::time_of_day::{Sky, TimeOfDay};
use crate::workshop::Workshop;
use gpu::scene::{NodeKey, Store, Uniforms};
use shared::math::Vec3;
use shared::random::Random;

/// Игрок глазами погоды. Оси города: x на восток, y на север.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeatherViewer {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub pitch: f64,
    /// высота земли под ногами
    pub ground: f64,
    pub eye_height: f64,
}

/// Кадр, который надо посчитать.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeatherFrame {
    pub dt: f64,
    /// секунды с запуска
    pub now: f64,
    /// камера в осях сцены
    pub eye: Vec3,
    pub viewer: WeatherViewer,
    pub water_level: f64,
    /// уровень картинки от 0 до 3
    pub quality: u8,
    pub has_volume_clouds: bool,
    /// настройка зерна и виньетки: при нуле капель на стекле нет
    pub lens: f64,
    pub is_in_car: bool,
    /// слабое устройство: облака попроще
    pub is_lite: bool,
    /// облегчённая картинка города: в ясную погоду облаков нет, пока погоду не сменят
    pub is_city_graphics: bool,
    /// сколько узоров ещё не испечено
    pub bakes_left: usize,
    /// ширина экрана к высоте
    pub aspect: f64,
}

/// Где погода рисует и что меняет.
pub struct WeatherStage<'a> {
    pub workshop: &'a mut dyn Workshop,
    pub store: &'a mut Store,
    pub scene: NodeKey,
    /// общие значения шейдеров
    pub shared: &'a Uniforms,
    pub random: &'a mut dyn Random,
}

/// Что случилось за кадр.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeatherNews {
    /// ударила молния: расстояние до неё в метрах, по нему слышен гром
    pub thunder: Option<f64>,
    /// земля высохла: небо пора посчитать заново через [`Weather::goal`]
    pub has_dried: bool,
}

/// Погода: облака, дождь, снег, гроза, капли, подсветка молнией.
#[derive(Debug)]
pub struct Weather {
    kind: WeatherKind,
    time: Option<TimeOfDay>,
    /// до этого времени переходы мгновенные
    hurried_until: f64,
    sky: SkyState,
    clouds: Clouds,
    materials: Option<WeatherMaterials>,
    precipitation: Precipitation,
    volume: VolumeClouds,
    lite: LiteClouds,
}

impl Weather {
    pub fn new(shared: &Uniforms) -> Self {
        Self {
            kind: WeatherKind::Clear,
            time: None,
            hurried_until: f64::NEG_INFINITY,
            sky: SkyState { cloud_height: 1670.0, aurora: 0.0 },
            clouds: Clouds::new(shared),
            materials: None,
            precipitation: Precipitation::new(),
            volume: VolumeClouds::default(),
            lite: LiteClouds::new(),
        }
    }

    pub fn kind(&self) -> WeatherKind {
        self.kind
    }

    /// Сила дождя от 0 до 1.
    pub fn pour(&self) -> f64 {
        self.precipitation.pour
    }

    /// Вспышка молнии от 0 до 1.
    pub fn flash(&self) -> f64 {
        self.precipitation.flash
    }

    /// Небо времени суток под нынешней погодой.
    pub fn goal(&mut self, time: TimeOfDay) -> Sky {
        let preset = time.sky();
        if preset.winter != 0.0 {
            (self.precipitation.dry_left, self.precipitation.bow_left) = (0.0, 0.0);
        }
        if self.time != Some(time) {
            self.time = Some(time);
            self.clouds.offset = offset_of(time);
            self.clouds.hurry(4);
            self.volume.shadow.outdate();
        }
        sky_under_weather(preset, self.kind, self.precipitation.dry_left > 0.0)
    }

    pub fn set(&mut self, kind: WeatherKind) {
        if kind != self.kind {
            self.precipitation.turn(self.kind, kind);
            self.kind = kind;
            self.clouds.urgent = 4;
        }
    }

    /// Ближайшие 0,4 секунды погода меняется сразу.
    pub fn hurry(&mut self, now: f64) {
        self.hurried_until = now + 0.4;
        self.clouds.hurry(9);
    }

    /// Создаёт материалы облаков и сетки осадков. Иначе они появятся, когда понадобятся.
    pub fn prepare(&mut self, stage: &mut WeatherStage) {
        self.materials.get_or_insert_with(|| WeatherMaterials::new(stage.workshop, stage.store, stage.shared, &self.clouds.uniforms));
        self.precipitation.create_meshes(stage);
    }

    pub fn step(&mut self, stage: &mut WeatherStage, frame: &WeatherFrame) -> WeatherNews {
        let is_idle = self.materials.is_none() && self.precipitation.meshes.is_none();
        if frame.is_city_graphics && !frame.has_volume_clouds && self.kind == WeatherKind::Clear && is_idle {
            return WeatherNews::default();
        }
        let is_lite = frame.is_lite && self.kind != WeatherKind::Aurora;
        let lite_material = is_lite.then(|| self.lite.prepare(stage, &self.clouds));
        if is_lite {
            self.precipitation.create_meshes(stage);
        } else if self.materials.is_none() {
            self.prepare(stage);
        }

        let (kind, is_hurried) = (self.kind, frame.now < self.hurried_until);
        let sky = SkyMood { kind, aurora: self.sky.aurora, is_hurried };
        let news = self.precipitation.step(stage, self.materials.as_ref(), &self.clouds, frame, sky);
        let Precipitation { flash, cloud_proximity: proximity, .. } = self.precipitation;
        let mood = CloudMood { kind, time: self.time, is_hurried, flash, proximity };
        if let Some(material) = lite_material {
            if stage.workshop.is_ready(stage.store, material) {
                self.lite.step(stage, &mut self.clouds, frame, &mut self.sky, mood);
            }
        } else if let Some(materials) = &self.materials
            && [materials.noise, materials.dome].into_iter().all(|material| stage.workshop.is_ready(stage.store, material))
        {
            self.volume.step(stage, materials, &mut self.clouds, frame, &mut self.sky, mood);
        }
        news
    }

    /// Подсвечивает город вспышкой. Зовут после неба, оно каждый кадр ставит цвета заново.
    pub fn light_by_flash(&self, shared: &Uniforms) {
        light_by_flash(shared, self.precipitation.flash);
    }

    /// Показывает осадки в проходе рисования: в отражении их нет, кроме молнии.
    pub fn show(&self, store: &mut Store, is_shown: bool) {
        self.precipitation.show(store, is_shown);
    }
}
