use city::tiles::{BuildingTile, StreetTile};
use render::tiles::TileLayer;

/// Заказ: какую плитку построить.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileJob {
    pub layer: TileLayer,
    pub tile: usize,
}

/// Построенная плитка.
#[derive(Clone, Debug)]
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
