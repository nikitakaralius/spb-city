mod pavement;

use crate::pacing::Chore;
use crate::part::{Part, Setup, TrackWalker};
use crate::world::World;
use indexmap::IndexMap;
use play::people::{Target, TownPeople};
use play::police::squad::{self, SLOTS};
use play::shots::{PoolLayers, Pools};
use render::camera::Camera;
use render::frame_view::FrameView;
use render::post::WalkerTrack;
use render::settings::Setting;
use render::stage::Stage;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use std::rc::Rc;
use world::people::crowd::drawing::{CrowdDrawing, CrowdMoment};
use world::people::crowd::person::{People as Folk, PersonId};
use world::people::crowd::plazas::{PlazaStep, Plazas};
use world::people::crowd::reactions::{Reactions, Viewer};
use world::people::crowd::screen::CrowdScreen;
use world::people::sitters::{Chair, IceGearScreen, Sitters, SittersMoment, SittingWeather};
use world::people::stage::Stage as Square;
use world::people::street::StreetCar;
use world::people::town_street::{StreetIndex, TownStreet, WalkerPlaces};
use world::people::tram_passengers::{PassengerTram, TramMoment, TramPassengers};
use world::people::walkers::{MakeWay, StreetMoment, WalkerDemand, Walkers, make_way_for_player};
use world::physics::loose::Passerby;
use world::traffic::cars::StreetPerson;
use world::traffic::density::{Crowd, crowd_factor};

pub use pavement::{Crossing, among_people};

/// С такой высоты людей уже не видно.
const TOO_HIGH: f64 = 420.;
/// С такой высоты не видно сидящих.
const SITTERS_HIGH: f64 = 70.;
/// Вода выше этого: улицы затоплены, людей на них нет.
const FLOODED: f64 = -0.2;

/// Люди города и всё, что делает с ними огонь.
#[derive(Default)]
pub struct Crowded {
    /// кто упал, кто бежит и кто отпрыгивает
    pub town: TownPeople,
    /// все люди города по номерам
    pub folk: Folk,
    /// прохожие и пассажиры этого кадра: в них попадают и они пугаются
    pub crowd: Vec<PersonId>,
    /// площадка с полицейскими этого игрока
    pub stage: Square,
    /// другие игроки и их полицейские; кладёт сеть
    pub guests: Vec<Target>,
}

/// Прохожие, сидящие и те, кто попал под огонь.
pub struct People {
    pub around: Crowded,
    pub walkers: Walkers,
    pub sitters: Sitters,
    pub passengers: TramPassengers,
    /// кровь на асфальте и стенах
    pub pools: Pools,
    /// кто вскрикнул с прошлого раза, голос от 0 до 1; забирает звук
    pub cries: Vec<f64>,
    /// люди уличных сценок: рисуются вместе с толпой; кладёт их хозяин
    pub extras: Vec<PersonId>,
    /// часы людей: секунды, как у шейдеров
    pub clock: f64,
    reactions: Reactions,
    plazas: Plazas,
    index: StreetIndex,
    places: WalkerPlaces,
    trams: IndexMap<u32, PassengerTram>,
    shown: Vec<PersonId>,
    /// сколько секунд накопилось до этого расчёта, ноль: в этом кадре люди только скользят
    step_dt: f64,
    is_hidden: bool,
    tracks: IndexMap<PersonId, WalkerTrack>,
    drawing: CrowdDrawing,
    screen: CrowdScreen,
    gear: IceGearScreen,
    puddles: PoolLayers,
}

impl People {
    pub fn new(setup: &mut Setup) -> Self {
        let scene = &mut setup.stage.scene;
        Self {
            around: Crowded { stage: squad::build_squad(SLOTS), ..Crowded::default() },
            walkers: Walkers::default(),
            sitters: Sitters::default(),
            passengers: TramPassengers::default(),
            pools: Pools::default(),
            cries: vec![],
            extras: vec![],
            clock: 0.,
            reactions: Reactions::default(),
            plazas: Plazas::default(),
            index: StreetIndex::new(setup.city),
            places: WalkerPlaces::new(setup.city),
            trams: IndexMap::new(),
            shown: vec![],
            step_dt: 0.,
            is_hidden: true,
            tracks: IndexMap::new(),
            drawing: CrowdDrawing::default(),
            screen: CrowdScreen::default(),
            gear: IceGearScreen::default(),
            puddles: PoolLayers::new(scene),
        }
    }

    /// Где на карте нарисованы идущие рядом.
    pub fn drawn_places(&self) -> impl Iterator<Item = (PersonId, [f64; 2])> {
        self.drawing.places()
    }

    /// Убирает прохожих: игрока перенесли или улицы затопило.
    fn clear(&mut self) {
        let Crowded { folk, crowd, .. } = &mut self.around;
        self.walkers.clear(folk);
        self.passengers.clear(folk);
        crowd.clear();
        self.shown.clear();
        self.trams.clear();
    }
}

/// Полоска дорожек и улиц вокруг игрока, по которой ходят люди.
fn step_walkers(world: &mut World, stage: &Stage, dt: f64) {
    let viewer = viewer(world);
    let clock = Rc::clone(&world.platform.clock);
    let World { people, streets, ground, town, player, outdoors, random, .. } = world;
    let People { around: Crowded { folk, .. }, walkers, sitters, reactions, index, places, clock: now, .. } = people;
    walkers.sidewalks.set_yards(town.around.yards());
    let cars: Vec<StreetCar> = streets.traffic.cars().iter().map(StreetCar::from).collect();
    let street = TownStreet { index, ground, rails: &streets.rails, roads: &streets.roads, cars: &cars };
    let graphics = &stage.scene.graphics;
    let care = &graphics.care;
    let demand = WalkerDemand {
        sky: crowd_factor(Crowd::Walkers, outdoors.day.sky()),
        crowd: graphics.settings[Setting::Crowd],
        device: care.crowd,
        economy: if graphics.economy > 0 { 0.7 } else { 1. },
        lean: match graphics {
            _ if care.is_weak => 1.,
            _ if graphics.is_lean => 0.5,
            _ if care.is_middling => 0.6,
            _ => 1.,
        },
    };
    let clock = || clock.now();
    let moment = StreetMoment {
        world: &street,
        viewer,
        is_on_foot: player.mode == PlayerMode::Walk,
        player_height: player.ground,
        now: *now,
        dt,
        demand,
        obstacles: sitters.obstacles.list(),
        clock: &clock,
    };
    walkers.step(folk, reactions, &mut places.around(&ground.city, streets.roads.drivable(), &clock), &moment, random);
}

fn viewer(world: &World) -> Viewer {
    let player = &world.player;
    Viewer { x: player.x, y: player.y, yaw: player.yaw, eye_height: player.eye_height, is_driving: player.mode == PlayerMode::Car }
}

/// Пассажиры ждут, садятся, едут и выходят; двери открывают они же.
fn step_passengers(world: &mut World, dt: f64) {
    let World { people, streets, ground, player, random, .. } = world;
    let People { around: Crowded { folk, .. }, passengers, trams, .. } = people;
    let on_line = &mut streets.trams.trams;
    trams.retain(|id, _| on_line.iter().any(|tram| tram.id == *id));
    let mut ridden = None;
    for tram in on_line.iter() {
        let seen = trams.entry(tram.id).or_insert_with(|| PassengerTram { number: tram.id.into(), ..PassengerTram::default() });
        (seen.speed, seen.wait, seen.color_seed) = (tram.speed, tram.wait, tram.color_seed);
        (seen.path_distance, seen.stop_distance) = (tram.path_distance, tram.stop_distance);
        (seen.stop_side_distance, seen.skips_boarding) = (tram.stop_side_distance.unwrap_or(0.), tram.has_no_stop);
        seen.z = tram.height.unwrap_or(0.);
        seen.sections = tram.place.map(|place| place.sections.map(|car| [car.x, car.y, car.yaw]));
        if let Some(place) = tram.place {
            (seen.x, seen.y, seen.distance) = (place.x, place.y, place.distance);
            seen.is_chizhik = is_on_chizhik_line([place.x, place.y], tram.color_seed);
        }
        if tram.has_player {
            ridden = Some(seen.number);
        }
    }
    // порядок тот же, что у трамваев на линии: по месту в нём ищут точку пути
    let mut list: Vec<PassengerTram> = on_line.iter().filter_map(|tram| trams.get(&tram.id).copied()).collect();
    let moment = TramMoment {
        dt,
        player: [player.x, player.y],
        player_yaw: player.yaw,
        ridden,
        path_point: &|index, along| on_line[index].point_at(along),
        is_inside_building: &|x, y| ground.is_inside_building(x, y),
        ground: &|x, y, level| ground.height(x, y, level),
    };
    passengers.step(folk, &mut list, &moment, random);
    for (tram, seen) in on_line.iter_mut().zip(list) {
        (tram.wait, tram.door_openness) = (seen.wait, seen.door_openness);
        trams.insert(tram.id, seen);
    }
    let on_foot = passengers.list().iter().filter_map(|passenger| folk.get(passenger.id)).filter(|man| !man.is_hidden);
    streets.tram_passengers = on_foot.map(|man| [man.x, man.y, man.z]).collect();
}

fn is_on_chizhik_line([x, y]: [f64; 2], color_seed: f64) -> bool {
    x > 5300. && y > -2600. && y < 4600. && color_seed < 0.6
}

/// Сидящие, дети и рыбаки.
fn step_sitters(world: &mut World) {
    let World { people, streets, ground, town, player, outdoors, props, moment, .. } = world;
    let People { around: Crowded { folk, .. }, sitters, index, clock, .. } = people;
    let street = TownStreet { index, ground, rails: &streets.rails, roads: &streets.roads, cars: &[] };
    let (around, loose) = (&town.around, &props.loose);
    let prop_tiles = around.prop_tiles();
    let is_chair_home = |chair: Chair| {
        let tile = prop_tiles.iter().find(|tile| tile.index == chair.tile);
        tile.is_some_and(|tile| chair.index < tile.spots.len() && loose.is_at_home(tile, chair.index))
    };
    let sky = outdoors.day.sky();
    let moment = SittersMoment {
        world: &street,
        sea: &outdoors.drawing.sea,
        tiles: &around.sitting_tiles(),
        tiles_version: around.version(),
        water_stairs: &|x, y| around.water_stairs(shared::city::tile_index_at(x, y)?),
        is_chair_home: &is_chair_home,
        weather: SittingWeather { winter: sky.winter, wetness: sky.wetness, night: sky.night },
        water_level: outdoors.flood.water_level(),
        player: [player.x, player.y],
        now: *clock,
        clock: moment.now,
    };
    sitters.step(folk, &moment);
}

/// Гуляющие по площадям.
fn step_plazas(world: &mut World, stage: &Stage, dt: f64) -> Vec<PersonId> {
    let viewer = viewer(world);
    let World { people, streets, ground, player, outdoors, random, .. } = world;
    let People { around: Crowded { folk, .. }, plazas, reactions, sitters, index, clock, .. } = people;
    let street = TownStreet { index, ground, rails: &streets.rails, roads: &streets.roads, cars: &[] };
    let (at, height, is_on_foot) = ([player.x, player.y], player.ground, player.mode == PlayerMode::Walk);
    let is_walkable = |x: f64, y: f64| {
        sitters.obstacles.is_free(x, y)
            && !ground.is_inside_building(x, y)
            && !ground.landmark_walls.contains(x, y)
            && !ground.is_water(x, y)
    };
    let step = PlazaStep {
        viewer,
        now: *clock,
        dt,
        density: crowd_factor(Crowd::Walkers, outdoors.day.sky()) * stage.scene.graphics.settings[Setting::Crowd],
        is_walkable: &is_walkable,
        make_way: &mut |person, dt| {
            let way = MakeWay { player: at, player_height: height, is_on_foot, is_walking: true, dt, previous: None };
            make_way_for_player(person, &street, false, way);
        },
    };
    plazas.step(folk, reactions, step, random)
}

/// Кого видят водители и кто задевает предметы.
fn tell_neighbours(world: &mut World) {
    let World { people: People { around: Crowded { folk, .. }, walkers, shown, .. }, props, streets, .. } = world;
    let on_foot = walkers.list().iter().filter_map(|&id| Some((id, folk.get(id)?))).filter(|(_, man)| man.is_placed());
    streets.walkers = on_foot
        .map(|(id, man)| StreetPerson {
            id: id.to_number() as u32,
            x: man.x,
            y: man.y,
            z: man.z,
            yaw: man.heading(),
            speed: man.speed,
            is_on_road: man.is_on_road,
            wait_time: man.wait_time,
        })
        .collect();
    let standing = shown.iter().filter_map(|&id| folk.get(id)).filter(|man| man.is_placed() && !man.is_sitting && !man.is_hidden);
    let passersby = standing.map(|man| Passerby { x: man.x, y: man.y, height: man.z, yaw: man.heading(), speed: man.speed });
    props.passing.passersby = passersby.collect();
}

impl Part for People {
    fn live(world: &mut World, stage: &mut Stage, dt: f64) {
        world.people.clock = world.moment.seconds % 3600.;
        world.people.step_dt = 0.;
        let water_level = world.outdoors.flood.water_level();
        step_passengers(world, if water_level > FLOODED { 0. } else { dt });
        let is_low = world.player.eye_height <= TOO_HIGH && world.player.mode != PlayerMode::Sub;
        world.people.is_hidden = !is_low || water_level > FLOODED;
        if world.people.is_hidden {
            if is_low {
                world.people.clear();
            }
            return tell_neighbours(world);
        }
        let step_dt = world.pacer.go(Chore::People, dt);
        if step_dt == 0. {
            return;
        }
        let is_battle = world.launch.is_battle;
        if !is_battle {
            step_walkers(world, stage, step_dt);
        }
        let People { walkers, passengers, around, .. } = &mut world.people;
        around.crowd = walkers.list().iter().copied().chain(passengers.list().iter().map(|passenger| passenger.id)).collect();
        let has_sitters = world.player.eye_height < SITTERS_HIGH && !is_battle;
        if has_sitters {
            step_sitters(world);
        }
        let on_plazas = step_plazas(world, stage, step_dt);
        let People { around, sitters, shown, extras, step_dt: waiting, .. } = &mut world.people;
        shown.clone_from(&around.crowd);
        if has_sitters {
            shown.extend(sitters.shown().iter().map(|sitter| sitter.id));
        }
        shown.extend(on_plazas);
        shown.extend(extras.iter());
        *waiting = step_dt;
        tell_neighbours(world);
    }

    fn show_figures(world: &mut World, stage: &mut Stage, track: TrackWalker<'_>) {
        let (view, viewer) = (world.view, viewer(world));
        let World { people, pacer, random, outdoors, moment, .. } = world;
        let origin = [view.x.round(), view.y.round()];
        let People { around, shown, tracks, reactions, drawing, screen, gear, sitters, puddles, pools, clock, .. } = people;
        let scene = &mut stage.scene;
        puddles.show(scene, pools, *clock);
        if people.is_hidden {
            drawing.hide();
            return screen.hide(scene);
        }
        let sky = outdoors.day.sky();
        if people.step_dt > 0. {
            tracks.retain(|id, _| around.folk.is_present(*id));
            let graphics = &scene.graphics;
            let quality = if graphics.is_light_desktop() { 0 } else { graphics.level().max(if graphics.requested > 2 { 3 } else { 0 }) };
            let mut moment = CrowdMoment {
                viewer,
                origin,
                now: *clock,
                is_winter: sky.winter > 0.4,
                rain: scene.shared.pour.number(),
                night: sky.night,
                quality,
                is_lean: graphics.is_lean,
                has_breath: true,
                can_build: &mut || pacer.job(Chore::People),
                track: Some(&mut |id, [x, y, height]| track(tracks.entry(id).or_default(), Vec3::new(x, height, -y)) as f64),
            };
            drawing.draw(&mut around.folk, shown, reactions, &mut moment, random);
        } else {
            drawing.glide(moment.dt);
        }
        screen.show(scene, drawing);
        if people.step_dt > 0. {
            gear.show(scene, sitters, &around.folk, origin);
        }
    }

    /// Люди под огнём: падают, бегут и отпрыгивают.
    fn step(world: &mut World, _: &mut Stage, _: f64) {
        let mut random = super::field::fork(&mut world.random);
        among_people(world, &mut random, TownPeople::step);
        world.people.pools.step(world.people.clock);
    }

    fn arrive(world: &mut World, _: &mut Stage) {
        world.people.clear();
    }

    fn show(world: &mut World, _: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        // модели прохожих собираются, пока город закрыт
        if view.is_veiled {
            world.people.drawing.warm(world.outdoors.day.sky().winter > 0.4);
        }
    }
}
