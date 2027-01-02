//! Свободные предметы на улице: урны, самокаты, стулья, мячи, снеговики, а с ними птицы и ткань.

mod alarms;
mod birds;
mod games;
mod groups;
mod gusts;
mod kinds;
mod obstacles;
mod reactions;
mod refresh;
mod shapes;
mod slots;
mod stock;
mod street;
mod survey;
mod wall_grids;

use shared::geometry::PropMesh;
use shared::js;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::random::Random;

pub use birds::{Bird, Birds};
pub use groups::PropKind;
pub use kinds::{MANNEQUIN_PARTS, MANNEQUIN_PLACES, Thing, body_type};
pub use shapes::ShapeBuilder;
pub use slots::{SlotChanges, SlotMesh, SlotVertices};
pub use stock::{DrawShape, PropUnit, SpotState};
pub use street::{
    CityStreet, EmbankmentWall, MovingTram, Passerby, PlayerBody, PropTile, Spot, SpotKind, Street, StreetCar, StreetEvent, StreetFrame,
    StreetNews, StreetSound, TileKey,
};

use super::cloth::{Cloth, ClothFrame, UmbrellaStand};
use super::rigid::PhysicsWorld;
use alarms::CarAlarms;
use games::{Bowling, Goal};
use gusts::Gusts;
use reactions::Loudness;
use refresh::Scan;
use stock::PropStock;

const PHYSICS_STEP: f64 = 1.0 / 60.0;
/// Выше этого предметов не видно.
const HIGHEST_EYES: f64 = 90.0;

/// Все свободные предметы города.
#[derive(Clone, Debug)]
pub struct LooseProps {
    stock: PropStock,
    boat_slot: usize,
    pub birds: Birds,
    pub cloth: Cloth,
    scan: Option<Scan>,
    loudness: Loudness,
    alarms: CarAlarms,
    goal: Goal,
    bowling: Bowling,
    gusts: Gusts,
    is_anything_moving: bool,
    is_visible: bool,
    accumulator: f64,
}

impl LooseProps {
    /// `boat`: катер игрока, он живёт в той же сетке.
    pub fn new(boat: &PropMesh, random: &mut dyn Random) -> Self {
        let mut draw = |shape: &mut dyn FnMut(&mut dyn ShapeBuilder)| {
            let mut mesh = PropMesh::default();
            shape(&mut mesh);
            mesh
        };
        Self::with_shapes(boat, random, &mut draw)
    }

    /// То же со своим способом рисовать модели.
    pub fn with_shapes(boat: &PropMesh, random: &mut dyn Random, draw: &mut DrawShape) -> Self {
        let mut stock = PropStock::new();
        stock.add_set(true, draw);
        let lite_birds = birds::add_slots(&mut stock.mesh, true, draw);
        let boat_slot = stock.mesh.append(boat);
        stock.add_set(false, draw);
        let rich_birds = birds::add_slots(&mut stock.mesh, false, draw);
        Self {
            stock,
            boat_slot,
            birds: Birds::new([lite_birds, rich_birds], random),
            cloth: Cloth::default(),
            scan: None,
            loudness: Loudness::default(),
            alarms: CarAlarms::default(),
            goal: Goal::default(),
            bowling: Bowling::default(),
            gusts: Gusts::default(),
            is_anything_moving: false,
            is_visible: false,
            accumulator: 0.0,
        }
    }

    pub fn physics(&self) -> &PhysicsWorld {
        &self.stock.physics
    }

    pub fn physics_mut(&mut self) -> &mut PhysicsWorld {
        &mut self.stock.physics
    }

    pub fn mesh(&self) -> &SlotMesh {
        &self.stock.mesh
    }

    pub fn mesh_mut(&mut self) -> &mut SlotMesh {
        &mut self.stock.mesh
    }

    /// Слот катера: его матрицу ставит тот, кто за рулём.
    pub fn boat_slot(&self) -> usize {
        self.boat_slot
    }

    /// Рисовать ли сетку в этом кадре.
    pub fn is_visible(&self) -> bool {
        self.is_visible
    }

    pub fn units(&self, kind: PropKind) -> &[PropUnit] {
        self.stock.units_of(kind)
    }

    /// Что стоит на местах плитки, пока её ещё не обходили: None.
    pub fn spots(&self, tile: TileKey) -> Option<&[SpotState]> {
        self.stock.tile_spots.get(&tile).map(Vec::as_slice)
    }

    /// Стоит ли предмет там, где его поставили: тогда плитка не рисует свою копию.
    pub fn is_at_home(&self, tile: &PropTile, spot: usize) -> bool {
        let is_taken = self.spots(tile.key()).is_some_and(|spots| matches!(spots[spot], SpotState::Taken(_)));
        let SpotKind::Prop(kind) = tile.spots[spot].kind else { return false };
        let units = self.units(kind);
        is_taken
            && units.iter().find(|unit| unit.is_present && unit.spot == Some((tile.key(), spot))).is_some_and(|unit| {
                let (place, [x, y]) = (self.stock.physics.bodies[unit.bodies.start].place, tile.spots[spot].at);
                (place.x - x).abs() + (place.z + y).abs() < 0.12
            })
    }

    /// Пора ли переставлять предметы вокруг игрока: это долго, и на это просят разрешения, см. [`StreetFrame::may_rescan`].
    pub fn wants_rescan(&self, frame: &StreetFrame) -> bool {
        PropStock::wants_refresh(self.scan, frame)
    }

    /// Бросает предмет в сцену. Возвращает номер тела.
    pub fn spawn(&mut self, kind: PropKind, place: Vec3, velocity: Vec3, is_rich: bool, random: &mut dyn Random) -> usize {
        self.stock.spawn(kind, place, velocity, is_rich, random)
    }

    /// Тяжёлые предметы не пускают игрока сквозь себя: возвращает поправленное место на карте.
    pub fn push_out(&self, at: [f64; 2], feet: f64) -> [f64; 2] {
        obstacles::push_out(&self.stock.physics.bodies, at, feet)
    }

    fn simulate(&mut self, frame: &StreetFrame, random: &mut dyn Random, events: &mut Vec<StreetEvent>) {
        self.accumulator = js::min(self.accumulator + frame.dt, 0.07);
        let mut steps = 0;
        while self.accumulator >= PHYSICS_STEP {
            self.accumulator -= PHYSICS_STEP;
            steps += 1;
            if steps <= 4 {
                self.gusts.step(&mut self.stock, frame, random);
                self.stock.step_physics(frame, &mut self.loudness, &mut self.alarms, events);
            }
        }
    }

    fn step_cloth(
        &mut self,
        frame: &StreetFrame,
        paint_atlas: &mut dyn FnMut() -> bool,
        random: &mut dyn Random,
        events: &mut Vec<StreetEvent>,
    ) {
        let physics = &self.stock.physics;
        let stand = |unit: &PropUnit| {
            let body = &physics.bodies[unit.bodies.start];
            UmbrellaStand { variant: unit.variant, place: body.place, rotation: body.rotation }
        };
        let stands: Vec<_> = self.stock.units_of(PropKind::Table).iter().filter(|unit| unit.is_present).map(stand).collect();
        let cloth_frame = ClothFrame {
            dt: frame.dt,
            time: frame.time,
            mode: frame.mode,
            is_rich: frame.is_rich,
            winter: frame.winter,
            wetness: frame.wetness,
            player: frame.player,
            street: frame.street,
            tiles: frame.tiles,
            bodies: &physics.bodies,
            stands: &stands,
        };
        for flap in self.cloth.step(&cloth_frame, paint_atlas, random) {
            let at = [flap.at.x, flap.at.z];
            self.loudness.play(StreetSound::Flap, flap.strength * 9.0, at, physics.time(), &frame.player, events);
        }
    }

    /// Кадр улицы. `paint_atlas` рисует картинки ткани, см. [`Cloth::step`].
    pub fn step(&mut self, frame: &StreetFrame, paint_atlas: &mut dyn FnMut() -> bool, random: &mut dyn Random) -> Vec<StreetEvent> {
        let mut events = Vec::new();
        let player = frame.player;
        let is_hidden = frame.mode == PlayerMode::Sub || (frame.mode == PlayerMode::Intro && !frame.is_intro_shown);
        if is_hidden || player.eyes >= HIGHEST_EYES {
            self.is_visible = false;
            return events;
        }
        self.stock.mesh.move_origin_to(player.x, -player.y);
        if frame.mode != PlayerMode::Boat {
            self.stock.mesh.hide(self.boat_slot);
        }
        self.stock.grids.pump(&player, frame.street);
        self.stock.refresh(&mut self.scan, frame);
        obstacles::collect(&mut self.stock.physics, frame, self.is_anything_moving);
        obstacles::wake_touched(&mut self.stock.physics);
        let physics = &self.stock.physics;
        self.is_anything_moving = physics.awake_count() > 0 || physics.bodies.iter().any(|body| body.is_awake);
        self.simulate(frame, random, &mut events);
        gusts::spill_urns(&mut self.stock, frame, random);
        self.goal.step(&mut self.stock, &mut events);
        self.alarms.step(frame.dt, &player, &mut events);
        if self.bowling.is_on(frame, self.is_anything_moving) {
            self.bowling.step(&mut self.stock, frame, &mut events);
        }
        self.stock.pose_moving(self.accumulator * 60.0);
        self.birds.step(frame, &self.stock.physics.bodies, &mut self.stock.mesh, random, &mut events);
        self.step_cloth(frame, paint_atlas, random, &mut events);
        self.stock.mesh.reindex();
        self.is_visible = !self.stock.mesh.indices.is_empty();
        events
    }
}
