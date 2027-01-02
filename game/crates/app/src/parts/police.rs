//! Полиция: звёзды розыска, пешие и погоня. В бою её нет.

use super::field::{Field, fork};
use crate::part::{Part, Setup, TrackWalker};
use crate::screen::pages::Page;
use crate::world::World;
use play::kill::Kill;
use play::net::peers::Rival;
use play::net::protocol::Mode;
use play::police::Beat;
use play::police::chase::SirenSound;
use play::police::patrol::PoliceShot;
use play::police::screen::{BarOwner, LifeBars, MAP_DOT, PoliceOnMap, ShotArrow, Stars};
use play::police::squad::{self, SLOTS};
use render::camera::Camera;
use render::frame_view::FrameView;
use render::stage::Stage;
use shared::art::{draw_triangle, fill_mark};
use shared::js;
use shared::math::Vec4;
use std::f64::consts::TAU;
use std::sync::Arc;
use world::people::stage::screen::StageScreen;

const LONGEST_STEP: f64 = 0.05;
const LONGEST_ARROW_STEP: f64 = 0.1;
const BLUE: &str = "#2f6bff";
/// Размер площадки с полицейскими для отсечения по кадру.
const SQUAD_SIZE: f64 = 300.;

/// Розыск, патрули и погоня.
pub struct Police {
    /// пусто в бою и пока полиция сама ходит
    pub police: Option<play::police::Police>,
    /// другие игроки в розыске рядом; кладёт сеть
    pub rivals: Vec<Rival>,
    /// чужие полицейские с полосками здоровья; кладёт сеть
    pub officers: Vec<BarOwner>,
    /// рядом есть другие игроки: при них полиция не ждёт закрытого меню; кладёт сеть
    pub has_company: bool,
    /// выстрелы полиции этого игрока; забирает сеть
    pub shots: Vec<PoliceShot>,
    /// сколько полицейских игрок убил; при сервере забирает сеть, без него часть сама показывает череп
    pub killed: usize,
    /// откуда попали в игрока
    pub arrow: ShotArrow,
    /// новость о сирене в этом кадре; нет: слышно то же, что и раньше
    pub siren: Option<SirenSound>,
    /// меняется вместе с улицами вокруг игрока
    pub streets_version: u64,
    streets: Option<(Arc<[usize]>, bool)>,
    stars: Stars,
    bars: LifeBars,
    lights: Option<Vec4>,
    /// в который раз позвали площадку с полицейскими
    visit: u64,
    is_standing: [bool; SLOTS],
    screen: Option<StageScreen>,
}

impl Police {
    pub fn new(setup: &mut Setup) -> Self {
        Self {
            police: (!setup.launch.is_battle).then(play::police::Police::default),
            rivals: vec![],
            officers: vec![],
            has_company: false,
            shots: vec![],
            killed: 0,
            arrow: ShotArrow::default(),
            siren: None,
            streets_version: 0,
            streets: None,
            stars: Stars::default(),
            bars: LifeBars::default(),
            lights: None,
            visit: 0,
            is_standing: [false; SLOTS],
            screen: None,
        }
    }

    /// Начинает заново: в бою её нет.
    pub fn start_over(&mut self, is_battle: bool) {
        self.police = (!is_battle).then(play::police::Police::default);
        self.rivals.clear();
        self.officers.clear();
        self.shots.clear();
        (self.has_company, self.killed, self.siren, self.lights) = (false, 0, None, None);
        (self.arrow, self.stars, self.bars) = (ShotArrow::default(), Stars::default(), LifeBars::default());
        (self.streets, self.is_standing) = (None, [false; SLOTS]);
    }

    /// Мигают ли огни своей погони.
    pub const fn has_lights(&self) -> bool {
        self.lights.is_some()
    }

    /// Сколько звёзд.
    pub fn level(&self) -> usize {
        self.police.as_ref().map_or(0, |police| police.wanted.level)
    }
}

/// Следит, сменились ли улицы, по которым ездит погоня.
fn watch_streets(world: &mut World) {
    let World { police, streets, ground, .. } = world;
    let roads = streets.roads.drivable();
    let is_raised = ground.palace_bridge.raise() > 0.;
    if police.streets.as_ref().is_none_or(|(known, was_raised)| !Arc::ptr_eq(known, roads) || *was_raised != is_raised) {
        police.streets = Some((Arc::clone(roads), is_raised));
        police.streets_version += 1;
    }
}

/// Зовёт площадку с фигурами к игроку, пока полиция нужна.
fn gather(world: &mut World) {
    let World { police: part, people, player, ground, .. } = world;
    let Some(police) = &mut part.police else { return };
    let stage = &mut people.around.stage;
    if !police.wanted.is_on() && !police.patrol.is_deployed() {
        stage.dismiss();
        return;
    }
    stage.call(player.x, player.y, |x, y, below| ground.height(x, y, below));
    if std::mem::replace(&mut part.visit, stage.visit()) != stage.visit() {
        police.patrol.cops.fill(None);
        part.is_standing = [false; SLOTS];
    }
}

/// Ставит фигуры полицейских туда, где они сейчас.
fn stand(world: &mut World) {
    let World { police: part, people, .. } = world;
    let Some(police) = &part.police else { return };
    let stage = &mut people.around.stage;
    for (slot, (cop, was_standing)) in police.patrol.cops.iter().zip(&mut part.is_standing).enumerate() {
        match cop {
            Some(cop) if !cop.is_down => squad::show_cop(stage, cop),
            None if *was_standing => stage.hide(slot),
            _ => {}
        }
        *was_standing = cop.is_some();
    }
}

/// Что полиция показывает на экране.
struct Sketch {
    marks: PoliceOnMap,
    lights: Option<[[f64; 2]; 2]>,
    owners: Vec<BarOwner>,
}

fn sketch(police: &play::police::Police, beat: &Beat<'_>) -> Sketch {
    let owners = police.report(beat.world).into_iter().map(|officer| BarOwner {
        id: officer.number.into(),
        health: officer.health.into(),
        is_driving: officer.place.mode == Mode::Car,
        x: officer.place.x,
        y: officer.place.y,
        height: officer.place.height,
    });
    Sketch { marks: police.on_map(beat), lights: police.chase.lights(beat, &police.wanted), owners: owners.collect() }
}

fn show_on_screen(world: &mut World) {
    let camera = super::weapon::sight_of(world).camera;
    let now = world.moment.now;
    let mut bars = std::mem::take(&mut world.police.bars);
    let officers = std::mem::take(&mut world.police.officers);
    let mut random = fork(&mut world.random);
    let seen = Field::new(world).with_police(&mut random, |police, beat| {
        let Sketch { marks, lights, mut owners } = sketch(police, beat);
        owners.extend_from_slice(&officers);
        (marks, lights, bars.show(beat, &camera, &owners, now))
    });
    world.police.bars = bars;
    world.police.officers = officers;
    let Some((marks, lights, wounded)) = seen else { return };
    world.police.lights = lights.map(|[[x, z], [tail_x, tail_z]]| Vec4::new(x, z, tail_x, tail_z));
    let shown = &mut world.screen.shown;
    shown.wounded = wounded;
    shown.stars = Some(world.police.stars.clone());
    shown.mini_marks.push(Box::new(move |canvas, scale, edge| {
        for mark in marks.marks(scale, edge) {
            canvas.begin_path();
            match mark.turn {
                Some(turn) => draw_triangle(canvas, mark.at, turn),
                None => canvas.arc(mark.at[0], mark.at[1], MAP_DOT, 0., TAU),
            }
            fill_mark(canvas, BLUE);
        }
    }));
}

impl Part for Police {
    fn connect(world: &mut World, stage: &mut Stage) {
        if world.launch.is_battle || world.police.screen.is_some() {
            return;
        }
        let World { police, people, studio, .. } = world;
        police.screen = Some(StageScreen::new(&mut stage.scene, &people.around.stage, squad::draw_label(studio), SQUAD_SIZE));
    }

    fn show(world: &mut World, stage: &mut Stage, _: &FrameView, _: &Camera, _: f64) {
        if let Some(lights) = world.police.lights {
            stage.scene.shared.sirens.set(lights);
        }
    }

    fn show_figures(world: &mut World, stage: &mut Stage, track: TrackWalker<'_>) {
        let World { police, people, player, .. } = world;
        if let Some(screen) = &police.screen {
            screen.show(&mut stage.scene, &mut people.around.stage, [player.x, player.y], player.eye_height, track);
        }
    }

    fn step(world: &mut World, _: &mut Stage, dt: f64) {
        let arrow = &mut world.police.arrow;
        arrow.step(js::min(LONGEST_ARROW_STEP, dt));
        let look = arrow.look([world.player.x, world.player.y], world.player.yaw);
        world.screen.shown.shots.extend(look);
        if world.police.police.is_none() {
            return;
        }
        watch_streets(world);
        let is_paused = !world.police.has_company && (world.screen.page() != Page::Game || world.is_map_open);
        if !is_paused {
            gather(world);
        }
        let mut random = fork(&mut world.random);
        let siren = Field::new(world).with_police(&mut random, |police, beat| police.step(beat, js::min(LONGEST_STEP, dt), is_paused));
        world.police.siren = siren.flatten();
        stand(world);
        let Police { police: Some(police), stars, .. } = &mut world.police else { return };
        stars.show(&police.wanted);
        show_on_screen(world);
        if !world.weapon.is_online {
            world.police.shots.clear();
            for _ in 0..std::mem::take(&mut world.police.killed) {
                let kill = Kill { name: "Полицейский".into(), is_officer: true, is_head: false, distance: 0. };
                world.weapon.show_kill(&kill, world.moment.now);
            }
        }
    }
}
