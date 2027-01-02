use super::Car;
use crate::platform::{FileAnswer, Files};
use crate::world::World;
use canvas::Studio;
use play::car::{Cockpit, CockpitMotion, CockpitWeather, MirrorCar, SkidLayer, WallClock};
use render::camera::Camera;
use render::frame_view::FrameView;
use render::scene::Scene;
use render::stage::Stage;
use shared::driving::vehicles::vehicles;
use shared::js;
use std::collections::HashMap;
use std::sync::Arc;
use world::traffic::close_cars::{CloseCarMeshes, CloseCars, CloseView};
use world::traffic::drawing::CarLook;

/// В Петербурге на три часа больше, чем по Гринвичу.
const TOWN_HOURS: f64 = 3.;
/// Дольше этого шейдеров салона не ждут.
const LONGEST_WAIT: f64 = 6000.;

/// Кузова, которые видно целиком.
enum Bodies {
    /// Модели ещё едут.
    Waiting(HashMap<&'static str, Arc<[u8]>>),
    Ready(CloseCarMeshes),
    /// Модель не приехала: машины из потока остаются со своими кузовами.
    Missing,
}

impl Bodies {
    fn load(&mut self, files: &dyn Files) {
        let Self::Waiting(loaded) = self else { return };
        let models = || vehicles().iter().filter(|model| !model.is_stock).map(|model| model.id);
        for id in models() {
            if loaded.contains_key(id) {
                continue;
            }
            match files.read(&format!("models/{id}.glb")) {
                FileAnswer::Ready(bytes) => {
                    loaded.insert(id, bytes);
                }
                FileAnswer::Waiting => {}
                FileAnswer::Failed(_) => {
                    *self = Self::Missing;
                    return;
                }
            }
        }
        if models().all(|id| loaded.contains_key(id)) {
            let meshes = CloseCarMeshes::new(|id| loaded[id].to_vec());
            *self = meshes.map_or(Self::Missing, Self::Ready);
        }
    }
}

/// Своя машина на экране: салон, кузов и следы шин.
pub(super) struct CarLooks {
    /// огни в потоке
    pub lights: CarLook,
    cockpit: Option<Cockpit>,
    motion: CockpitMotion,
    bodies: Bodies,
    close_cars: CloseCars,
    skid: SkidLayer,
    asked_at: Option<f64>,
}

fn clock_on_dashboard(date: f64) -> WallClock {
    let minutes = (date / 60_000.).floor() + TOWN_HOURS * 60.;
    WallClock { hours: (minutes / 60.).rem_euclid(24.) as u32, minutes: minutes.rem_euclid(60.) as u32 }
}

impl CarLooks {
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            lights: CarLook::default(),
            cockpit: None,
            motion: CockpitMotion::default(),
            bodies: Bodies::Waiting(HashMap::new()),
            close_cars: CloseCars::default(),
            skid: SkidLayer::new(scene),
            asked_at: None,
        }
    }

    /// Собирает салон, когда игрок подошёл к машине. Ответ: можно ли садиться.
    pub fn prepare(&mut self, stage: &mut Stage, studio: &Studio, date: f64, now: f64) -> bool {
        let asked_at = *self.asked_at.get_or_insert(now);
        if self.cockpit.is_none() {
            let cockpit = Cockpit::new(&mut stage.scene, studio, clock_on_dashboard(date));
            cockpit.warm(stage);
            self.cockpit = Some(cockpit);
            return false;
        }
        !stage.renderer.is_busy() || now - asked_at > LONGEST_WAIT
    }

    pub fn aim(&self, scene: &Scene) {
        if let Some(cockpit) = &self.cockpit {
            cockpit.aim(scene);
        }
    }
}

fn show_cockpit(world: &mut World, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
    let is_inside = world.car.is_inside();
    let World { car, streets, .. } = world;
    let Car { vehicle, looks: CarLooks { cockpit, motion, .. }, blinked, .. } = car;
    *blinked = None;
    let Some(cockpit) = cockpit else { return };
    if !is_inside {
        cockpit.hide(&mut stage.scene);
        return;
    }
    let shared = &stage.scene.shared;
    let (pouring, snowfall) = (shared.pour.number(), shared.snowfall.number());
    let weather = CockpitWeather { pouring, snowfall, night: view.sky.night, time: view.clock };
    let behind = streets.traffic.cars().iter();
    let behind = behind.map(|car| MirrorCar { x: car.x, y: car.y, color_seed: car.color_seed, is_bus: car.is_bus });
    let body = vehicle.body_matrix();
    let (pose, clicked) = motion.step((&vehicle.state, vehicle.turn_signal), (&body, camera.position), &weather, behind, dt);
    *blinked = clicked;
    cockpit.show(&mut stage.scene, &pose);
}

fn show_bodies(world: &mut World, stage: &mut Stage, view: &FrameView) {
    let is_inside = world.car.is_inside();
    let World { car, streets, platform, net, .. } = world;
    let Car { vehicle, looks: CarLooks { bodies, close_cars, .. }, crew, .. } = car;
    bodies.load(&*platform.files);
    let Bodies::Ready(meshes) = bodies else { return };
    vehicle.dress_parked(&mut streets.standing);
    let close = CloseView {
        eye: [view.x, view.y],
        is_inside,
        model: vehicle.car.garage.model(),
        own: vehicle.own_body(&streets.standing, view.clock),
        has_proxy: &|driver| net.has_car_of(driver),
    };
    let shown = close_cars.step(crew, &close);
    // вблизи машина соседа нарисована целиком, простой кузов внутри неё лишний
    for (owner, id) in net.session.iter().flat_map(|session| session.cars.ids()).filter(|(owner, _)| owner.officer == 0) {
        if let Some(car) = streets.standing.get_mut(id) {
            car.is_body_hidden = shown.hidden.contains(&owner.target.into());
        }
    }
    meshes.show(&mut stage.scene, &shown);
}

pub(super) fn show(world: &mut World, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
    show_bodies(world, stage, view);
    show_cockpit(world, stage, view, camera, js::min(dt, 0.05));
    let Car { vehicle, looks, .. } = &mut world.car;
    looks.skid.show(&mut vehicle.car.traces.marks);
}
