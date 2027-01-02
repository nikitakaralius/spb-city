//! Памятники города: что построить, что показать и где у них стены.

pub mod bridge;
pub mod details;
pub mod distances;
pub mod labels;
pub mod merger;
pub mod nearness;
pub mod plan;
mod shapes;
pub mod streamer;
mod walls;
pub mod workshop;

use std::sync::Arc;

use city::landmarks::construction::PreviewCell;
use render::meshes::MeshKey;
use render::night::NightLights;
use render::scene::Scene;
use shared::math::Mat4;

use crate::office::Courier;
use crate::physics::ground::{CityGround, WallSegment, curb_segments};
use crate::props::{TowerKind, Towers};
use bridge::{Bridge, FestivalShip};
use distances::{ScreenLook, first_ranges, loading_distances, shown_distances};
use labels::Labels;
use nearness::Viewer;
use plan::SightsPlan;
use shapes::{add_packed, packed_geometries};
use streamer::Streamer;
pub use walls::bridge_walls;
use workshop::{BuiltCore, BuiltDistant, Delivery, Order, Reply, Workshop};

/// Где игрок и какого размера кадр.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SightsMoment {
    pub viewer: Viewer,
    pub look: ScreenLook,
    /// миллисекунды
    pub now: f64,
}

/// Башни: опоры электропередачи и краны.
struct TowerGroups {
    pylons: Towers,
    cranes: Towers,
}

/// Все памятники города.
pub struct Sights {
    plan: Arc<SightsPlan>,
    workshop: Workshop,
    streamer: Streamer,
    /// грубые памятники вокруг игрока, пока строятся настоящие
    preview: Vec<MeshKey>,
    pub labels: Labels,
    pub bridge: Option<Bridge>,
    pub ship: Option<FestivalShip>,
    /// огни на крыльях ещё не догнали мост
    has_bridge_moved: bool,
    towers: TowerGroups,
    retries: u32,
    has_failed: bool,
    is_ready: bool,
    /// грубые памятники, которые стоят, пока строятся настоящие, уже приехали
    has_preview: bool,
}

impl Sights {
    pub fn new(scene: &mut Scene, plan: Arc<SightsPlan>, send: Courier) -> Self {
        let towers = TowerGroups {
            pylons: Towers::new(scene, TowerKind::PowerPylon, plan.pylons.clone(), vec![[180.0, 2200.0], [330.0, 3600.0], [450.0, 5000.0]]),
            cranes: Towers::new(scene, TowerKind::TowerCrane, plan.cranes.clone(), vec![[220.0, 3000.0], [420.0, 4500.0], [600.0, 6500.0]]),
        };
        Self {
            workshop: Workshop::new(first_ranges(&scene.graphics), send),
            plan,
            streamer: Streamer::new(scene),
            preview: Vec::new(),
            labels: Labels::default(),
            bridge: None,
            ship: None,
            has_bridge_moved: false,
            towers,
            retries: 0,
            has_failed: false,
            is_ready: false,
            has_preview: false,
        }
    }

    /// Памятники рядом с игроком уже стоят.
    pub fn is_ready(&self) -> bool {
        self.is_ready
    }

    /// Построить памятники не вышло и после повторов.
    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    /// Сколько ещё строить: первый заказ, далёкие группы вокруг и виды, которые уже распаковываются.
    pub fn left(&self, viewer: &Viewer) -> usize {
        if self.has_failed {
            return 0;
        }
        usize::from(!self.is_ready) + self.streamer.left(viewer)
    }

    /// Вокруг места запуска памятники уже стоят, хотя бы грубые.
    pub fn is_shown_nearby(&self) -> bool {
        self.is_ready || self.has_preview || self.has_failed
    }

    /// Ставит всё, что построилось. В первый раз заказывает памятники вокруг точки.
    pub fn receive(&mut self, scene: &mut Scene, ground: &mut CityGround, at: [f64; 2]) {
        if !self.streamer.is_started() && !self.workshop.is_busy() && !self.has_failed {
            self.workshop.start(Order::Core { tags: self.labels.tags(), preview: !self.is_ready }, at);
        }
        loop {
            match self.workshop.take() {
                Delivery::Nothing => break,
                Delivery::Reply(reply) => self.accept(scene, ground, reply),
                Delivery::Finished => self.streamer.finish(),
                Delivery::Failed => self.fail(),
            }
        }
        while let Some(unpacked) = self.workshop.take_unpacked() {
            self.streamer.finish_unpacking(scene, unpacked.entry, unpacked.level, unpacked.mesh);
        }
        self.streamer.install_sent(scene);
        // грубые уходят, когда на их месте уже стоят настоящие
        if self.is_ready && self.streamer.is_all_installed() {
            self.preview.drain(..).for_each(|mesh| scene.drop_mesh(mesh));
        }
    }

    fn fail(&mut self) {
        const MOST_RETRIES: u32 = 2;
        if self.streamer.is_started() {
            self.streamer.fail();
        } else {
            self.retries += 1;
            self.has_failed = self.retries > MOST_RETRIES;
        }
    }

    fn accept(&mut self, scene: &mut Scene, ground: &mut CityGround, reply: Reply) {
        match reply {
            Reply::Preview(cells) => {
                self.preview = cells.into_iter().flat_map(|cell| add_preview(scene, cell)).collect();
                self.has_preview = true;
            }
            Reply::Core(core) => self.add_core(scene, ground, *core),
            Reply::Distant(BuiltDistant { cells, batches, solids, tops }) => {
                ground.add_landmark_segments(solids.iter().map(|wall| WallSegment::from_slice(wall)));
                ground.landmark_tops.add(&tops);
                self.streamer.add_cells(scene, cells, batches);
            }
            Reply::Boxes(areas) => self.streamer.set_areas(areas),
            Reply::Shape { entry, level, shape } => self.streamer.add_shape(scene, entry, level, shape),
            Reply::NearReady => self.is_ready = true,
        }
    }

    fn add_core(&mut self, scene: &mut Scene, ground: &mut CityGround, core: BuiltCore) {
        let BuiltCore { cells, batches, solids, tops, tags, bridge, ship } = core;
        let [outlines, ..] = &solids;
        let outlines: Vec<WallSegment> = outlines.iter().map(|wall| WallSegment::from_slice(wall)).collect();
        ground.landmark_walls.set_outlines(&outlines);
        ground.landmark_tops.add(&tops);
        let curbs = curb_segments(&ground.city);
        let details = details::walls();
        let walls = solids.iter().flatten().map(|wall| WallSegment::from_slice(wall));
        ground.add_landmark_segments(
            walls.chain(bridge_walls()).chain(curbs).chain(details.iter().map(|wall| WallSegment::from_slice(wall))),
        );
        ground.palace_bridge.place = Some(bridge.place);
        self.labels.lift(&tags);
        self.streamer.add_cells(scene, cells, batches);
        self.bridge = Some(Bridge::new(scene, bridge));
        self.ship = Some(FestivalShip::new(scene, ship));
    }

    /// Разводит или сводит мост. Командует им `CityGround::palace_bridge`.
    pub fn step_bridge(&mut self, ground: &mut CityGround, dt: f64) {
        ground.palace_bridge.step(dt);
        if let Some(bridge) = &mut self.bridge {
            self.has_bridge_moved |= bridge.turn_leaves(ground.palace_bridge.leaf_turn());
        }
    }

    /// Зажигает огни на Лахте, кранах и крыльях моста и водит их за крыльями. Зовёт хозяин ночных огней.
    pub fn light_towers(&mut self, scene: &mut Scene, night: &mut NightLights) {
        let Some(bridge) = &self.bridge else { return };
        if !night.has_towers() {
            night.add_towers(scene, &bridge.tower_landmarks(self.plan.red_tips()), &bridge.leaf_matrices());
        } else if self.has_bridge_moved {
            night.move_leaves(&scene.store, &bridge.leaf_matrices());
        }
        self.has_bridge_moved = false;
    }

    /// Выбирает вид каждому памятнику и просит недостающее.
    pub fn show(&mut self, scene: &mut Scene, moment: &SightsMoment) {
        let SightsMoment { viewer, look, now } = *moment;
        let at = [viewer.x, viewer.y];
        let quality = scene.graphics.level();
        self.towers.pylons.update(scene, at, quality);
        self.towers.cranes.update(scene, at, quality);
        if !self.streamer.is_started() {
            return;
        }
        let (shown, loading) = (shown_distances(&scene.graphics, &look), loading_distances(&scene.graphics, &look));
        self.streamer.choose_levels(scene, viewer, &shown);
        self.streamer.step(scene, &mut (&mut self.workshop, at), &loading, now);
    }

    /// Готовит место, куда игрок перенесётся. true: памятники там уже стоят. Зовут каждый кадр, потом `forget_place`.
    pub fn prepare_place(&mut self, scene: &mut Scene, moment: &SightsMoment, at: [f64; 2]) -> bool {
        const RADII: [f64; 2] = [170.0, 420.0];
        const MOBILE_RADII: [f64; 2] = [130.0, 0.0];
        if !self.streamer.is_started() {
            return self.has_failed;
        }
        let radii = if scene.graphics.device.is_mobile { MOBILE_RADII } else { RADII };
        let loading = loading_distances(&scene.graphics, &moment.look);
        let from = [moment.viewer.x, moment.viewer.y];
        self.streamer.aim(scene, &mut (&mut self.workshop, from), &loading, moment.now, (at, radii))
    }

    /// Есть ли вокруг точки хотя бы грубые памятники.
    pub fn is_rough_ready(&self, at: [f64; 2], radius: f64) -> bool {
        self.streamer.is_rough_ready(at, radius)
    }

    pub fn forget_place(&mut self) {
        self.streamer.forget_aim();
    }
}

fn add_preview(scene: &mut Scene, cell: PreviewCell) -> Vec<MeshKey> {
    let PreviewCell { x, z, bounds, mesh } = cell;
    let mut meshes = Vec::new();
    for geometry in packed_geometries(mesh, None).into_iter().flatten() {
        let geometry = scene.store.add_geometry(geometry);
        let key = add_packed(scene, geometry, [x, z], Mat4::IDENTITY);
        scene.meshes[key].bounds = Some(bounds);
        meshes.push(key);
    }
    meshes
}
