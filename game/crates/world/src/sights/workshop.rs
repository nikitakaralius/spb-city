//! Стройка памятников не в потоке кадра. За раз идёт один заказ, готовое приходит по кускам.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

use city::landmarks::cells::{CellKey, CellLevel, CollectedCell};
use city::landmarks::construction::{
    LandmarkCell, LandmarkSource, NearView, PreviewCell, WantedCells, build_distant_landmarks, build_preview, build_wanted_cells,
    distant_landmark_boxes,
};
use city::landmarks::core_scene::{CoreLandmarks, LandmarkTag, build_core_landmarks};
use shared::driving::surface::RaisedBridge;
use shared::geometry::{CompressedMesh, Mesh, MeshBuilder, PackedMesh};
use shared::landmarks::TopsPatch;
use shared::math::Vec3;
use wincode::{SchemaRead, SchemaWrite};

use super::merger::{FarShape, MergedBatch, merge_far_shapes};
use super::plan::SightsPlan;
use crate::office::{Abandoned, Courier, Done, Errand};

/// Далёкая группа и прямоугольники, вблизи которых её пора строить: от и до по x, от и до по z.
pub type DistantArea = (LandmarkSource, Vec<[f64; 4]>);

/// Клетки, которые надо достроить подробно.
#[derive(Clone, Debug, PartialEq, SchemaRead, SchemaWrite)]
pub struct CellOrder {
    pub source: LandmarkSource,
    /// номер памятника и его клетка
    pub cells: Vec<(usize, CellKey)>,
    /// строить только в круге: x, y, радиус
    pub circle: Option<[f64; 3]>,
}

/// Что построить.
#[derive(Clone, Debug, PartialEq, SchemaRead, SchemaWrite)]
pub enum Order {
    /// Центр города, храмы, Дворцовый мост и корабль. `preview`: сперва показать то, что рядом.
    Core {
        tags: Vec<LandmarkTag>,
        preview: bool,
    },
    /// Где стоят далёкие группы.
    Boxes,
    /// Далёкая группа; её памятники получат номера с `first`.
    Distant {
        source: LandmarkSource,
        first: usize,
    },
    Cells(CellOrder),
}

/// Заказ вместе с местом, вокруг которого строить подробно.
#[derive(Clone, Debug, PartialEq, SchemaRead, SchemaWrite)]
pub struct SightsOrder {
    pub order: Order,
    pub at: [f64; 2],
    pub ranges: [f64; 2],
}

/// Распаковать вид памятника.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub struct UnpackOrder {
    pub entry: usize,
    pub level: CellLevel,
    pub mesh: Arc<CompressedMesh>,
}

/// Памятник одной клетки: его виды приходят отдельно.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub struct BuiltCell {
    pub key: CellKey,
    pub source: LandmarkSource,
    pub index_count: usize,
    pub x: f64,
    pub z: f64,
    pub bounds: [f64; 6],
    pub far: FarView,
}

/// Грубый вид клетки.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub enum FarView {
    Missing,
    /// лежит в общей сетке
    Merged,
    Own(PackedMesh),
}

/// Дворцовый мост: пролёты, крылья и вокруг чего они поворачиваются.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub struct BuiltBridge {
    pub fixed_span: Mesh,
    pub leaves: [Mesh; 2],
    pub hinges: [Vec3; 2],
    pub axis: Vec3,
    pub place: RaisedBridge,
}

#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub struct BuiltCore {
    pub cells: Vec<BuiltCell>,
    pub batches: Vec<MergedBatch>,
    /// Стены: город, храмы, новые станции.
    pub solids: [Vec<[f64; 4]>; 3],
    pub tops: TopsPatch,
    pub tags: Vec<LandmarkTag>,
    pub bridge: BuiltBridge,
    pub ship: Mesh,
}

#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub struct BuiltDistant {
    pub cells: Vec<BuiltCell>,
    pub batches: Vec<MergedBatch>,
    pub solids: Vec<[f64; 4]>,
    pub tops: TopsPatch,
}

/// Вид памятника: готовый к показу или сжатый про запас.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub enum BuiltShape {
    Ready(PackedMesh),
    Packed(Arc<CompressedMesh>),
}

#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub enum Reply {
    Preview(Vec<PreviewCell>),
    Core(Box<BuiltCore>),
    Distant(BuiltDistant),
    Boxes(Vec<DistantArea>),
    Shape {
        entry: usize,
        level: CellLevel,
        shape: BuiltShape,
    },
    /// Всё, что рядом, приехало.
    NearReady,
}

#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub struct Unpacked {
    pub entry: usize,
    pub level: CellLevel,
    /// None: сжатые байты испорчены
    pub mesh: Option<PackedMesh>,
}

/// Чем кончилось ожидание ответа.
pub enum Delivery {
    Reply(Reply),
    /// Пока ничего нового.
    Nothing,
    Finished,
    Failed,
}

pub struct Workshop {
    ranges: [f64; 2],
    send: Courier,
    /// ответы на заказ, который сейчас строится; None внутри: заказ не удался
    replies: Option<Receiver<Option<Done>>>,
    unpacked: (Sender<Option<Done>>, Receiver<Option<Done>>),
}

impl Workshop {
    pub fn new(ranges: [f64; 2], send: Courier) -> Self {
        Self { ranges, send, replies: None, unpacked: channel() }
    }

    pub fn is_busy(&self) -> bool {
        self.replies.is_some()
    }

    /// Начинает строить. false: прошлый заказ ещё не готов.
    pub fn start(&mut self, order: Order, at: [f64; 2]) -> bool {
        if self.is_busy() {
            return false;
        }
        let (sender, receiver) = channel();
        (self.send)(Errand::Sights(SightsOrder { order, at, ranges: self.ranges }), sender);
        self.replies = Some(receiver);
        true
    }

    /// Бросает заказ: строитель остановится, когда захочет отдать следующий кусок. false: бросать нечего.
    pub fn stop(&mut self) -> bool {
        self.replies.take().is_some()
    }

    pub fn take(&mut self) -> Delivery {
        let Some(replies) = &self.replies else { return Delivery::Nothing };
        match replies.try_recv() {
            Ok(Some(Done::Sights(reply))) => Delivery::Reply(reply),
            Err(TryRecvError::Empty) => Delivery::Nothing,
            // другого ответа на заказ памятников не бывает
            Ok(_) => {
                self.replies = None;
                Delivery::Failed
            }
            Err(TryRecvError::Disconnected) => {
                self.replies = None;
                Delivery::Finished
            }
        }
    }

    pub fn unpack(&self, entry: usize, level: CellLevel, mesh: Arc<CompressedMesh>) {
        (self.send)(Errand::Unpack(UnpackOrder { entry, level, mesh }), self.unpacked.0.clone());
    }

    pub fn take_unpacked(&self) -> Option<Unpacked> {
        self.unpacked.1.try_iter().find_map(|done| if let Some(Done::Unpacked(unpacked)) = done { Some(unpacked) } else { None })
    }
}

pub(crate) fn unpack(UnpackOrder { entry, level, mesh }: UnpackOrder) -> Unpacked {
    Unpacked { entry, level, mesh: mesh.unpack().ok() }
}

/// Строит заказ и отдаёт его по кускам.
pub(crate) fn build_sights(
    plan: &SightsPlan,
    SightsOrder { order, at, ranges }: SightsOrder,
    hand_over: &mut dyn FnMut(Reply) -> Result<(), Abandoned>,
) -> Result<(), Abandoned> {
    Desk { hand_over, plan, view: NearView { at, ranges } }.build(order)
}

/// Строитель одного заказа.
struct Desk<'a> {
    hand_over: &'a mut dyn FnMut(Reply) -> Result<(), Abandoned>,
    plan: &'a SightsPlan,
    view: NearView,
}

impl Desk<'_> {
    fn send(&mut self, reply: Reply) -> Result<(), Abandoned> {
        (self.hand_over)(reply)
    }

    fn build(&mut self, order: Order) -> Result<(), Abandoned> {
        match order {
            Order::Core { tags, preview } => self.build_core(tags, preview),
            Order::Boxes => self.send(Reply::Boxes(distant_landmark_boxes(&self.plan.landmarks))),
            Order::Distant { source, first } => self.build_distant(source, first),
            Order::Cells(order) => self.build_cells(order),
        }
    }

    fn build_core(&mut self, mut tags: Vec<LandmarkTag>, has_preview: bool) -> Result<(), Abandoned> {
        const PREVIEW_RADIUS: f64 = 450.0;
        if has_preview {
            self.send(Reply::Preview(build_preview(&self.plan.landmarks, self.view.at, PREVIEW_RADIUS)))?;
        }
        let is_near = |center: [f64; 2], level| self.view.needs(center, level);
        let core = build_core_landmarks(&self.plan.landmarks.winter_palace, &self.plan.bridge_profile, &mut tags, &is_near);
        let CoreLandmarks { city_cells, metro_cells, solids, tops, palace_bridge, ship } = core;
        let of = |source| move |cell| LandmarkCell { source, cell };
        let cells = city_cells.cells.into_values().map(of(LandmarkSource::Core));
        let mut shelf = Shelf::new(0, cells.chain(metro_cells.cells.into_values().map(of(LandmarkSource::NewMetro))));
        let bridge = BuiltBridge {
            place: RaisedBridge {
                start_bank: palace_bridge.start_bank,
                end_bank: palace_bridge.end_bank,
                length: palace_bridge.length,
                leaf_start: palace_bridge.leaf_start,
                leaf_end: palace_bridge.leaf_end,
            },
            hinges: [palace_bridge.start_hinge, palace_bridge.end_hinge].map(Vec3::from),
            axis: Vec3::from(palace_bridge.axis).normalized(),
            fixed_span: whole(palace_bridge.fixed_span),
            leaves: [palace_bridge.start_leaf, palace_bridge.end_leaf].map(whole),
        };
        let (cells, batches) = shelf.describe();
        self.send(Reply::Core(Box::new(BuiltCore { cells, batches, solids, tops, tags, bridge, ship: whole(ship) })))?;
        self.send_near(shelf)
    }

    fn build_distant(&mut self, source: LandmarkSource, first: usize) -> Result<(), Abandoned> {
        let built = build_distant_landmarks(source, &self.plan.landmarks, self.view);
        let mut shelf = Shelf::new(first, built.cells.into_iter());
        let (cells, batches) = shelf.describe();
        self.send(Reply::Distant(BuiltDistant { cells, batches, solids: built.solids, tops: built.tops }))?;
        self.send_near(shelf)
    }

    /// Виды клеток, которые стоят рядом с игроком.
    fn send_near(&mut self, shelf: Shelf) -> Result<(), Abandoned> {
        for (entry, mut cell) in shelf.cells {
            for level in [CellLevel::Detailed, CellLevel::Middle] {
                if let Some(mesh) = cell.take(level) {
                    self.send(Reply::Shape { entry, level, shape: BuiltShape::Ready(mesh) })?;
                }
            }
        }
        self.send(Reply::NearReady)
    }

    fn build_cells(&mut self, CellOrder { source, cells, circle }: CellOrder) -> Result<(), Abandoned> {
        let entries: HashMap<CellKey, usize> = cells.into_iter().map(|(entry, key)| (key, entry)).collect();
        let wanted = WantedCells { source, keys: entries.keys().copied().collect(), circle, has_occlusion: true };
        for built in build_wanted_cells(&self.plan.landmarks, wanted) {
            let shape = BuiltShape::Packed(Arc::new(CompressedMesh::new(&built.mesh)));
            self.send(Reply::Shape { entry: entries[&built.key], level: built.level, shape })?;
        }
        Ok(())
    }
}

/// Памятники одного заказа с их номерами.
struct Shelf {
    cells: Vec<(usize, CollectedCell)>,
    sources: Vec<LandmarkSource>,
}

impl Shelf {
    fn new(first: usize, cells: impl Iterator<Item = LandmarkCell>) -> Self {
        let (sources, cells): (Vec<_>, Vec<_>) = cells.map(|LandmarkCell { source, cell }| (source, cell)).unzip();
        Self { cells: (first..).zip(cells).collect(), sources }
    }

    /// Описания памятников и грубые виды, склеенные в общие сетки.
    fn describe(&mut self) -> (Vec<BuiltCell>, Vec<MergedBatch>) {
        let mut shapes = Vec::new();
        let mut described = Vec::new();
        for (&mut (entry, ref mut cell), &source) in self.cells.iter_mut().zip(&self.sources) {
            let far = match cell.take(CellLevel::Far) {
                Some(mesh) => {
                    shapes.push(FarShape { entry, x: cell.x, z: cell.z, mesh });
                    FarView::Merged
                }
                None => FarView::Missing,
            };
            let CollectedCell { key, index_count, x, z, bounds, .. } = *cell;
            described.push(BuiltCell { key, source, index_count, x, z, bounds, far });
        }
        let first = self.cells.first().map_or(0, |cell| cell.0);
        let (batches, rejected) = merge_far_shapes(shapes);
        for shape in rejected {
            described[shape.entry - first].far = FarView::Own(shape.mesh);
        }
        (described, batches)
    }
}

fn whole(builder: MeshBuilder) -> Mesh {
    builder.finish().parts.into_iter().next().unwrap_or_default()
}
