use std::collections::VecDeque;

use city::tiles::{BuildingTile, CityGenerator, StreetTile};
use render::tiles::TileLayer;

/// Заказ: какую плитку построить.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct TileJob {
    pub layer: TileLayer,
    pub tile: usize,
}

/// Построенная плитка.
#[derive(Clone, Debug, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum BuiltTile {
    City(Box<BuildingTile>),
    Street(Box<StreetTile>),
    /// Не построилась: на её месте будет пусто.
    Failed(TileJob),
}

impl BuiltTile {
    pub fn job(&self) -> TileJob {
        match self {
            Self::City(tile) => TileJob { layer: TileLayer::City, tile: tile.tile },
            Self::Street(tile) => TileJob { layer: TileLayer::Detail, tile: tile.tile },
            Self::Failed(job) => *job,
        }
    }
}

/// Кто строит плитки в фоне: на компьютере пул потоков, в вебе воркеры.
pub trait TileBuilder {
    /// Сколько строителей сейчас без дела.
    fn idle(&self) -> usize;

    /// Берёт заказ. Если свободных нет, он ждёт своей очереди.
    fn start(&mut self, job: TileJob);

    /// Забирает готовые плитки в том порядке, в каком они построены.
    fn take_built(&mut self) -> Vec<BuiltTile>;

    /// Сколько строителей держать. Занятый уходит, когда достроит.
    fn set_size(&mut self, builders: usize);

    fn size(&self) -> usize;
}

impl BuiltTile {
    /// Строит плитку этим генератором.
    pub fn build(generator: &mut CityGenerator, job: TileJob) -> Self {
        match job.layer {
            TileLayer::City => Self::City(Box::new(generator.building_tile(job.tile))),
            TileLayer::Detail => Self::Street(Box::new(generator.street_tile(job.tile))),
        }
    }
}

/// Строит плитки прямо в кадре, по одной за раз: так игра работает и без потоков, только с заминками.
pub struct SlowBuilder {
    generator: CityGenerator,
    jobs: VecDeque<TileJob>,
}

impl SlowBuilder {
    pub fn new(generator: CityGenerator) -> Self {
        Self { generator, jobs: VecDeque::new() }
    }
}

impl TileBuilder for SlowBuilder {
    fn idle(&self) -> usize {
        usize::from(self.jobs.is_empty())
    }

    fn start(&mut self, job: TileJob) {
        self.jobs.push_back(job);
    }

    fn take_built(&mut self) -> Vec<BuiltTile> {
        self.jobs.pop_front().map(|job| BuiltTile::build(&mut self.generator, job)).into_iter().collect()
    }

    fn set_size(&mut self, _: usize) {}

    fn size(&self) -> usize {
        1
    }
}
