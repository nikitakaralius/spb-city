use super::aerial_clouds::AerialClouds;
use super::clouds::Clouds;
use super::lens_drops::LensDrops;
use super::lightning::{self, SPIRE};
use super::materials::WeatherMaterials;
use super::meshes::{PrecipitationMeshes, RAIN_DROPS, WeatherMesh};
use super::system::{WeatherFrame, WeatherNews, WeatherStage};
use crate::sky::WeatherKind;
use crate::workshop::Workshop;
use gpu::scene::{Store, Uniform, Uniforms};
use shared::js;
use shared::math::{Vec2, Vec3, Vec4, length2, lerp};
use shared::random::Random;

/// Осадки, ветер, вспышки и то, что после дождя.
#[derive(Debug)]
pub(super) struct Precipitation {
    /// сила дождя и снега, от 0 до 1
    pub pour: f64,
    pub snow: f64,
    /// сколько секунд ещё сохнет после дождя
    pub dry_left: f64,
    /// радуга: видимость и сколько секунд ей осталось
    pub bow: f64,
    pub bow_left: f64,
    /// яркость вспышки молнии, от 0 до 1
    pub flash: f64,
    flash_age: Option<f64>,
    next_bolt: f64,
    wind: [f64; 2],
    drift: [f64; 2],
    near: Uniform,
    pub meshes: Option<PrecipitationMeshes>,
    pub aerial: AerialClouds,
    /// насколько игрок уже в облаках
    pub cloud_proximity: f64,
    lens: LensDrops,
}

impl Precipitation {
    pub fn new() -> Self {
        Self {
            pour: 0.0,
            snow: 0.0,
            dry_left: 0.0,
            bow: 0.0,
            bow_left: 0.0,
            flash: 0.0,
            flash_age: None,
            next_bolt: 2.5,
            wind: [2.2, -1.0],
            drift: [0.0; 2],
            near: Uniform::new(0),
            meshes: None,
            aerial: AerialClouds::new(),
            cloud_proximity: 0.0,
            lens: LensDrops::default(),
        }
    }

    /// Погода сменилась.
    pub fn turn(&mut self, from: WeatherKind, to: WeatherKind) {
        let is_over = from.is_rainy() && matches!(to, WeatherKind::Clear | WeatherKind::Cloud);
        self.next_bolt = 2.5;
        self.dry_left = if is_over { 75.0 } else { 0.0 };
        self.bow_left = if is_over && to == WeatherKind::Clear { 70.0 } else { 0.0 };
    }

    pub fn create_meshes(&mut self, stage: &mut WeatherStage) {
        if self.meshes.is_none() {
            let meshes = PrecipitationMeshes::new(stage.workshop, stage.store, stage.scene, &self.near, stage.random);
            self.meshes = Some(meshes);
        }
    }

    fn step_wind(&mut self, kind: WeatherKind, dt: f64, now: f64, ease: f64, shared: &Uniforms) {
        let gust = 1.0 + 0.35 * js::sin(now * 0.31) + 0.25 * js::sin(now * 0.83 + 2.0);
        let speed = match kind {
            WeatherKind::Storm => 4.4,
            WeatherKind::Snow => 2.6,
            WeatherKind::Rain => 2.0,
            _ => 0.7,
        };
        self.wind = [lerp(self.wind[0], speed * 0.9 * gust, ease), lerp(self.wind[1], -speed * 0.42 * gust, ease)];
        let [x, y] = self.wind;
        self.drift = [self.drift[0] + x * dt, self.drift[1] + y * dt];
        shared.set("uWind", Vec3::new(x, y, 1.0));
        shared.set("uWsh", Vec2::from(self.drift));
    }

    /// Бьёт молнией в место сцены; отдаёт расстояние до игрока, с него придёт гром.
    pub fn strike(
        &mut self,
        store: &mut Store,
        shared: &Uniforms,
        cloud_base: f64,
        [viewer_x, viewer_y]: [f64; 2],
        [x, z]: [f64; 2],
        random: &mut dyn Random,
    ) -> f64 {
        if let Some(meshes) = &self.meshes {
            lightning::strike(meshes, store, cloud_base, [x, z], random);
        }
        self.flash_age = Some(0.0);
        let (dx, dz) = (x - viewer_x, z + viewer_y);
        let distance = length2(dx, dz);
        let bolt = shared.get("uBolt").expect("общее значение есть");
        bolt.set(Vec4 { x: dx / distance, z: dz / distance, ..bolt.vec4() });
        distance
    }

    /// Гроза сама решает, когда и куда ударить: иногда в шпиль, чаще туда, куда смотрит игрок.
    fn step_storm(&mut self, stage: &mut WeatherStage, clouds: &Clouds, frame: &WeatherFrame, kind: WeatherKind) -> Option<f64> {
        let mut thunder = None;
        if kind == WeatherKind::Storm {
            self.next_bolt -= frame.dt;
            if self.next_bolt < 0.0 {
                self.next_bolt = 2.5 + stage.random.unit() * 7.0;
                let viewer = frame.viewer;
                let is_spire = stage.random.unit() < 0.14 && length2(viewer.x - SPIRE[0], viewer.y + SPIRE[1]) > 250.0;
                let place = if is_spire {
                    [SPIRE[0], SPIRE[1]]
                } else {
                    let random = &mut *stage.random;
                    let distance = 900.0 + js::pow(random.unit(), 2.0) * 5200.0;
                    let degrees =
                        if random.unit() < 0.7 { viewer.yaw * 57.3 + (random.unit() - 0.5) * 70.0 } else { random.unit() * 360.0 };
                    let azimuth = degrees / 57.3;
                    [viewer.x + js::sin(azimuth) * distance, -viewer.y - js::cos(azimuth) * distance]
                };
                thunder = Some(self.strike(stage.store, stage.shared, clouds.shape[0], [viewer.x, viewer.y], place, stage.random));
            }
        }
        if let Some(age) = &mut self.flash_age {
            *age += frame.dt;
            let flash = lightning::flash_at(*age);
            self.flash = flash.unwrap_or(0.0);
            if flash.is_none() {
                self.flash_age = None;
            }
        } else {
            self.flash = 0.0;
        }
        thunder
    }

    /// Решает, что из осадков рисовать и сколько.
    fn choose(&mut self, workshop: &mut dyn Workshop, store: &mut Store, shared: &Uniforms, frame: &WeatherFrame) {
        let Some(meshes) = &mut self.meshes else { return };
        let (height, is_plain) = (frame.eye.y, frame.quality == 0);
        let ground = frame.viewer.ground;
        let mut choose = |mesh: &mut WeatherMesh, is_wanted: bool| mesh.is_on = is_wanted && workshop.is_ready(store, mesh.material);
        choose(&mut meshes.rain, self.pour > 0.02 && height < 700.0);
        choose(&mut meshes.splash, self.pour > 0.1 && height - ground < 14.0);
        let winter = shared.get("uWinter").expect("общее значение есть").number();
        choose(&mut meshes.snow, winter > 0.4 && height < 700.0);
        choose(&mut meshes.lightning, self.flash > 0.004);
        shared.set("uGy", js::max(js::or(ground, 0.0), frame.water_level));

        let drops = js::round(RAIN_DROPS as f64 * if is_plain { 0.55 } else { 1.0 } * self.pour) as usize;
        store[meshes.rain.geometry].set_draw_range(0, 6 * drops);
        store[meshes.splash.geometry].set_draw_range(0, 6 * if is_plain { 320 } else { 700 });
        let most = if frame.quality > 1 { 30000.0 } else { 22000.0 };
        let flakes = js::round(if is_plain { 0.6 } else { 1.0 } * lerp(5600.0, most, self.snow)) as usize;
        store[meshes.snow.geometry].set_draw_range(0, flakes);
    }

    pub fn step(
        &mut self,
        stage: &mut WeatherStage,
        materials: Option<&WeatherMaterials>,
        clouds: &Clouds,
        frame: &WeatherFrame,
        sky: SkyMood,
    ) -> WeatherNews {
        let SkyMood { kind, aurora, is_hurried } = sky;
        let (dt, shared) = (frame.dt, stage.shared);
        let ease = 1.0 - js::exp(-dt * if is_hurried { 60.0 } else { 1.1 });
        let goal = match kind {
            WeatherKind::Storm => 1.0,
            WeatherKind::Rain => 0.8,
            _ => 0.0,
        };
        self.pour = lerp(self.pour, goal, ease);
        if self.pour < 0.02 && goal == 0.0 {
            self.pour = 0.0;
        }
        self.snow = lerp(self.snow, if kind == WeatherKind::Snow { 1.0 } else { 0.0 }, ease);
        self.step_wind(kind, dt, frame.now, ease, shared);
        let was_drying = self.dry_left > 0.0;
        if was_drying {
            self.dry_left -= dt;
        }
        let has_dried = was_drying && self.dry_left <= 0.0;
        let has_bow = self.bow_left > 0.0 && self.bow_left < 66.0;
        self.bow = lerp(self.bow, if has_bow { 1.0 } else { 0.0 }, 1.0 - js::exp(-dt * 0.7));
        if self.bow_left > 0.0 {
            self.bow_left -= dt;
        }
        let thunder = self.step_storm(stage, clouds, frame, kind);

        let [night, winter] = ["uNight", "uWinter"].map(|name| shared.get(name).expect("общее значение есть").number());
        let bolt = shared.get("uBolt").expect("общее значение есть");
        bolt.set(Vec4 { w: self.flash, ..bolt.vec4() });
        shared.set("uPour", self.pour);
        shared.set("uSnow", self.snow);
        let rays = Vec4::new(
            self.pour * 0.8,
            self.flash * if night > 0.3 { 1.0 } else { 0.8 },
            self.bow * (1.0 - js::min(1.0, night * 2.5 + winter * 2.0)),
            aurora,
        );
        shared.set("uWx", rays);
        if self.meshes.is_some() {
            self.near.set(if frame.is_in_car { 1.1 } else { 0.0 });
            self.lens.step(stage.workshop, stage.store, shared, materials, frame, [self.pour, ease]);
            self.cloud_proximity = self.aerial.step(stage.workshop, stage.store, stage.scene, clouds, frame);
            self.choose(stage.workshop, stage.store, shared, frame);
        }
        WeatherNews { thunder, has_dried }
    }

    /// Включает осадки, молнию и облака под игроком для прохода рисования. Молнию видно и в отражении.
    pub fn show(&self, store: &mut Store, is_shown: bool) {
        if let Some(meshes) = &self.meshes {
            for mesh in [&meshes.rain, &meshes.splash, &meshes.snow] {
                mesh.show(store, is_shown);
            }
            meshes.lightning.show(store, true);
        }
        self.aerial.show(store, is_shown);
    }
}

/// Какая погода сейчас.
#[derive(Clone, Copy, Debug)]
pub(super) struct SkyMood {
    pub kind: WeatherKind,
    pub aurora: f64,
    /// переходы без ожидания
    pub is_hurried: bool,
}
