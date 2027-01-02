use crate::pacing::Chore;
use crate::part::{Part, Setup};
use crate::world::World;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::particles::Particles;
use render::settings::Setting;
use render::stage::Stage;
use shared::js::min;
use shared::motion::PlayerMode;
use world::physics::loose::{CityStreet, LooseProps, MovingTram, Passerby, PlayerBody, StreetCar, StreetEvent, StreetFrame};
use world::props::{PropModel, StreetScene};

/// Кто может задеть предметы. Каждая часть держит здесь своих.
#[derive(Clone, Debug, Default)]
pub struct Passing {
    pub passersby: Vec<Passerby>,
    pub cars: Vec<StreetCar>,
    pub standing_cars: Vec<StreetCar>,
    pub trams: Vec<MovingTram>,
    /// машина игрока, пока он за рулём
    pub driven: Option<StreetCar>,
    pub is_player_swimming: bool,
}

/// Предметы на улицах, птицы, ткань и частицы.
pub struct Props {
    pub loose: LooseProps,
    /// брызги, искры и пыль: сюда их кладут все
    pub particles: Particles,
    pub passing: Passing,
    /// что случилось с предметами за кадр: звуки и слова игроку
    pub events: Vec<StreetEvent>,
    street: StreetScene,
    /// предметы уже расставлены под заставкой
    is_warm: bool,
    /// угол обзора прошлого кадра
    fov: f64,
}

impl Props {
    pub fn new(setup: &mut Setup) -> Self {
        let scene = &mut setup.stage.scene;
        let loose = LooseProps::new(&PropModel::TourBoat.build(), setup.random);
        Self {
            street: StreetScene::new(scene, &loose, setup.studio),
            particles: Particles::new(scene),
            loose,
            passing: Passing::default(),
            events: vec![],
            is_warm: false,
            fov: 60.,
        }
    }
}

fn step_loose(world: &mut World, stage: &mut Stage, dt: f64) {
    let is_intro_shown = world.is_veiled;
    let World { props, town, player, outdoors, ground, moment, random, pacer, screen, .. } = world;
    let Props { loose, street, particles, passing, events, .. } = props;
    let sky = outdoors.day.sky();
    let is_rich = stage.scene.graphics.settings[Setting::Props] > 0.;
    let mut frame = StreetFrame {
        dt,
        time: moment.seconds % 3600.,
        mode: player.mode,
        is_intro_shown,
        is_rich,
        may_rescan: true,
        water: outdoors.flood.water_level(),
        winter: sky.winter,
        wetness: sky.wetness,
        night: sky.night,
        player: PlayerBody {
            x: player.x,
            y: player.y,
            eyes: player.eye_height,
            yaw: player.yaw,
            velocity: player.velocity,
            is_swimming: passing.is_player_swimming,
        },
        street: &CityStreet { ground, parapets: town.around.parapets(), sea: &outdoors.drawing.sea, wind: &outdoors.wind },
        tiles: &town.around.prop_tiles(),
        passersby: &passing.passersby,
        cars: &passing.cars,
        standing_cars: &passing.standing_cars,
        trams: &passing.trams,
        driven: passing.driven,
    };
    frame.may_rescan = loose.wants_rescan(&frame) && pacer.job(Chore::LooseProps);
    let happened = loose.step(&frame, &mut || street.paint_atlas(), random);
    for event in &happened {
        match event {
            StreetEvent::Puff(puff) => particles.cloud.emit(puff, random),
            StreetEvent::Splash { place, strength } => particles.cloud.splash(*place, *strength, random),
            StreetEvent::Drag(amount) => player.drag = min(1., player.drag + amount),
            StreetEvent::News(news) => screen.say(news.text(), moment.now),
            StreetEvent::Sound { .. } | StreetEvent::Cheer(_) => {}
        }
    }
    events.extend(happened);
    street.show(&mut stage.scene, loose, [player.x, player.y], is_rich);
}

fn step_particles(world: &mut World, stage: &mut Stage, dt: f64) {
    let World { props: Props { particles, fov, .. }, player, outdoors, ground, .. } = world;
    let water = outdoors.flood.water_level();
    let floor = if ground.is_water(player.x, player.y) || player.ground < 0. { water - 0.02 } else { 0.02 };
    let height = stage.scene.size.1.into();
    particles.step(&mut stage.scene, dt, height, *fov, floor);
    let now = outdoors.drawing.sea.time();
    for [x, y, strength] in particles.cloud.rings.drain(..) {
        outdoors.drawing.surface.wakes.splash(x, y, strength, now);
    }
}

impl Part for Props {
    fn live(world: &mut World, stage: &mut Stage, dt: f64) {
        world.props.events.clear();
        if world.player.mode == PlayerMode::Intro || stage.scene.graphics.is_weak_and_low() {
            return;
        }
        let loose_dt = world.pacer.go(Chore::LooseProps, dt);
        if loose_dt > 0. {
            step_loose(world, stage, loose_dt);
        }
        let effects_dt = world.pacer.go(Chore::Effects, dt);
        if effects_dt > 0. {
            step_particles(world, stage, effects_dt);
        }
    }

    fn show(world: &mut World, stage: &mut Stage, view: &FrameView, camera: &Camera, _: f64) {
        world.props.fov = camera.fov();
        // шейдеры предметов собираются, пока город закрыт
        if view.is_veiled && !world.props.is_warm && world.town.around.waiting() + world.town.around.streaming.missing() == 0 {
            world.props.is_warm = true;
            if !stage.scene.graphics.care.is_weak {
                step_loose(world, stage, 0.05);
            }
        }
    }
}
