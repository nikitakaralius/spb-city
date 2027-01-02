use crate::meshes::MeshKey;
use indexmap::IndexMap;

/// Плитка города, какой её видит рисование. Сами сетки строит мир.
#[derive(Clone, Debug, Default)]
pub struct DrawnTile {
    /// угол плитки на карте
    pub origin: [f64; 2],
    /// середина и половина высоты: x, высота, z, половина; None: плитку ещё не меряли
    pub cull_box: Option<[f64; 4]>,
    /// сетки доехали до видеокарты
    pub is_ready: bool,
    /// вся за домами; решает последний проход
    pub is_occluded: bool,
    /// верх самого высокого дома, м
    pub top: f64,
    pub meshes: Vec<MeshKey>,
    /// стены: их глубину рисуют заранее
    pub wall: Option<MeshKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum TileLayer {
    /// дома, дороги, деревья
    City,
    /// мелочь вблизи игрока
    Detail,
}

/// Плитки по номерам, в порядке появления.
#[derive(Clone, Debug, Default)]
pub struct Tiles {
    pub city: IndexMap<i32, DrawnTile>,
    pub detail: IndexMap<i32, DrawnTile>,
    /// меняется, когда плитка доехала или ушла
    pub version: u32,
    waiting: Vec<(TileLayer, i32)>,
}

impl Tiles {
    pub fn layer(&mut self, layer: TileLayer) -> &mut IndexMap<i32, DrawnTile> {
        match layer {
            TileLayer::City => &mut self.city,
            TileLayer::Detail => &mut self.detail,
        }
    }

    /// Плитка станет готовой, когда доедут все её сетки.
    pub fn await_upload(&mut self, layer: TileLayer, number: i32) {
        self.waiting.push((layer, number));
    }

    /// has_arrived: доехала ли сетка; None: её уже убрали.
    pub(crate) fn settle(&mut self, has_arrived: impl Fn(MeshKey) -> Option<bool>) {
        for at in (0..self.waiting.len()).rev() {
            let (layer, number) = self.waiting[at];
            let Some(tile) = self.layer(layer).get_mut(&number) else {
                self.waiting.remove(at);
                continue;
            };
            if tile.meshes.first().is_some_and(|&mesh| has_arrived(mesh).is_none()) {
                self.waiting.remove(at);
            } else if tile.meshes.iter().all(|&mesh| has_arrived(mesh) != Some(false)) {
                tile.is_ready = true;
                self.version += 1;
                self.waiting.remove(at);
            }
        }
    }

    /// Число, которое меняется вместе с набором плиток: по нему тени и карта света узнают о новых домах.
    pub fn layout_version(&self) -> usize {
        self.city.len() * 1000 + self.detail.len()
    }
}
