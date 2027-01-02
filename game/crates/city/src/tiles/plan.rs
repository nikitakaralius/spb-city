use std::ops::Range;

use shared::city::{
    BadPack, BridgeCeiling, CITY_MIN_X, CITY_MIN_Y, City, District, LetterStream, Passage, PointOfInterest, Road, StreetNode, TILE_COLUMNS,
    TILE_COUNT, TILE_SIZE, fountains, plantings::garden_paved_areas,
};
use shared::driving::{BridgeDeck, RoadPainter, mark_roads_with_tracks};
use shared::landmarks::{Clearing, STRELNA_YARD, elagin_palace, embankment_park};
use shared::traffic::{CityUsage, SignalPost, TrafficSignals};

use crate::geometry::houses::HouseIndex;

use super::lots::{extra_lots_and_paths, power_wires};
use super::{Junctions, PathStrip, PowerWire, SKIPPED_BRIDGES, TileIndex, TileLot, Tiled, bounds_of};

/// Участок земли: набережная, площадь, остров.
#[derive(Clone, Debug)]
pub struct GroundArea {
    pub outline: Vec<[f64; 2]>,
    pub layer: u8,
    pub is_hole: bool,
    /// Свой цвет в маске земли.
    pub mask_color: Option<[u8; 3]>,
}

/// Место и откуда на него смотрят: между ними не должно быть деревьев.
#[derive(Clone, Copy, Debug)]
pub struct ViewCorridor {
    pub place: [f64; 2],
    pub viewer: [f64; 2],
}

/// Что об игре надо знать генератору кроме карты.
#[derive(Clone, Debug, Default)]
pub struct Surroundings {
    /// Места, где плитка ничего не ставит.
    pub clear_spots: Vec<Clearing>,
    pub view_corridors: Vec<ViewCorridor>,
    /// Фонари эстакады рисует не плитка: так везде, кроме телефона.
    pub skips_diameter_lamps: bool,
    /// Слабый Android: вместо подробных крыш строятся плоские крышки.
    pub draws_roof_caps: bool,
}

/// Город, разложенный по плиткам. Собирается один раз и дальше не меняется.
pub struct CityPlan {
    /// Здесь `street_nodes` только вида 4 и пустой `paths`, всё остальное в плитках.
    pub city: City,
    roads: TileIndex,
    tram: TileIndex,
    rail: TileIndex,
    passages: TileIndex,
    paint_tracks: TileIndex,
    pub lots: Tiled<TileLot>,
    pub power_wires: Tiled<PowerWire>,
    pub paths: Tiled<PathStrip>,
    pub street_nodes: Tiled<StreetNode>,
    pub points_of_interest: Tiled<PointOfInterest>,
    pub signal_posts: Tiled<SignalPost>,
    pub ground_areas: Tiled<GroundArea>,
    pub junctions: Junctions,
    pub bridge_ceiling: Option<BridgeCeiling>,
    pub road_painter: RoadPainter,
    pub usage: CityUsage,
    pub houses: HouseIndex,
    /// Расчистки мест и фонтанов.
    pub clear_spots: Vec<Clearing>,
    pub view_corridors: Vec<ViewCorridor>,
    pub skips_diameter_lamps: bool,
    pub draws_roof_caps: bool,
}

/// Угол плитки в городе.
pub fn tile_origin(tile: usize) -> [f64; 2] {
    [CITY_MIN_X + (tile % TILE_COLUMNS) as f64 * TILE_SIZE, CITY_MIN_Y + (tile / TILE_COLUMNS) as f64 * TILE_SIZE]
}

fn pairs(points: &[f32]) -> impl Iterator<Item = [f64; 2]> {
    points.as_chunks::<2>().0.iter().map(|point| point.map(f64::from))
}

fn index_lines<'a>(lines: impl Iterator<Item = &'a [f32]>, pad: f64) -> TileIndex {
    let bounds: Vec<_> = lines.map(|line| bounds_of(pairs(line))).collect();
    TileIndex::new(&bounds, pad)
}

fn packed_ground_areas() -> Vec<GroundArea> {
    let mut letters = LetterStream::new(include_str!("../../data/ground-areas.txt").trim_end());
    let (mut x, mut y) = (0, 0);
    let mut areas = Vec::new();
    while !letters.is_over() {
        let header = letters.signed();
        let mut step = || {
            x += letters.signed();
            y += letters.signed();
            [x as f64 * 0.8, y as f64 * 0.8]
        };
        let outline = (0..header >> 2).map(|_| step()).collect();
        areas.push(GroundArea { outline, layer: (header >> 1 & 1) as u8, is_hole: header & 1 == 1, mask_color: None });
    }
    areas
}

fn ground_areas() -> Vec<GroundArea> {
    const LAKHTA_SITE: [[f64; 2]; 6] =
        [[-7935.0, 5231.0], [-7476.0, 5233.0], [-7492.0, 5400.0], [-7566.0, 5482.0], [-7715.0, 5482.0], [-7935.0, 5466.0]];
    let area = |outline, layer, mask_color| GroundArea { outline, layer, is_hole: false, mask_color };
    let mut areas = packed_ground_areas();
    areas.push(area(elagin_palace::spit_paved_area(), 1, None));
    areas.push(area(LAKHTA_SITE.to_vec(), 0, None));
    areas.push(area(STRELNA_YARD.to_vec(), 1, None));
    areas.extend(garden_paved_areas().map(|outline| area(outline, 1, Some([0, 0, 255]))));
    areas.extend(embankment_park::paved_areas().into_iter().map(|outline| area(outline, 1, None)));
    areas
}

fn is_skipped_bridge(city: &City, road: &Road) -> bool {
    SKIPPED_BRIDGES.contains(&city.name(road.name_index))
}

/// Районы вокруг города: участки, линии электропередачи, стройки, поезда метро.
pub fn open_district() -> Result<District, BadPack> {
    District::decode(include_str!("../../data/districts.txt").trim_end())
}

fn road_painter(city: &City) -> RoadPainter {
    const PALACE_BRIDGE: BridgeDeck = BridgeDeck { start: [-507.0, 342.5], end: [-353.0, 134.5], half_width: 11.0, runout: 7.0 };
    let mut painter = RoadPainter::default();
    let is_palace_bridge =
        |road: &&Road| road.is_bridge && road.heights.is_some() && road.points.len() > 10 && is_skipped_bridge(city, road);
    if let Some(road) = city.roads.iter().find(is_palace_bridge) {
        painter.prepare_deck(PALACE_BRIDGE, road);
    }
    painter
}

impl CityPlan {
    /// Разбирает карту и раскладывает её. `map`: содержимое `city.bin`, `routes`: `routes.json`.
    pub fn open(map: &[u8], routes: &[u8], around: Surroundings) -> Result<Self, BadPack> {
        Self::new(City::open(map, routes)?, around)
    }

    pub fn new(mut city: City, around: Surroundings) -> Result<Self, BadPack> {
        let district = open_district()?;
        city.rail.extend(district.rail_lines.iter().map(|line| line.as_flattened().iter().map(|&v| v as f32).collect()));

        let (extra_lots, extra_paths) = extra_lots_and_paths(include_str!("../../data/extra-lots.txt"));
        let mut lots: Vec<_> = district.lots.into_iter().map(|lot| TileLot { lot, is_extra: false }).collect();
        lots.extend(extra_lots);
        let strip = |path: shared::city::Path| PathStrip {
            kind: path.kind,
            points: path.points.iter().map(|&v| f64::from(v)).collect(),
            is_extra: false,
        };
        let mut paths: Vec<_> = std::mem::take(&mut city.paths).into_iter().map(strip).collect();
        paths.extend(extra_paths);

        let roads = index_lines(city.roads.iter().map(|road| &*road.points), 30.0);
        let paint_tracks = index_lines(city.tram.iter().map(|line| &**line), 30.0);
        for tile in 0..TILE_COUNT {
            let lines: Vec<&[f32]> = paint_tracks.get(tile).iter().map(|&line| &*city.tram[line]).collect();
            if !roads.get(tile).is_empty() {
                mark_roads_with_tracks(&mut city.roads, [(roads.get(tile), &*lines)]);
            }
        }
        let passages: Vec<_> = city.passages.iter().map(|passage| bounds_of(passage.path.as_chunks::<2>().0.iter().copied())).collect();
        let signals = TrafficSignals::new(&city);
        let street_nodes = city.street_nodes.clone();
        city.street_nodes.retain(|node| node.kind == 4);
        let mut clear_spots = around.clear_spots;
        clear_spots.extend(fountains().iter().map(|fountain| {
            let has_jets = fountain.basin.is_some_and(|basin| basin.jet_rows > 0);
            Clearing::new(fountain.x, fountain.y, if has_jets { 15.0 } else { fountain.radius + 1.0 })
        }));

        Ok(Self {
            tram: index_lines(city.tram.iter().map(|line| &**line), 4.0),
            rail: index_lines(city.rail.iter().map(|line| &**line), 4.0),
            passages: TileIndex::new(&passages, 1.0),
            lots: Tiled::new(lots, 1.0, |item| item.lot.outline.clone()),
            power_wires: Tiled::new(power_wires(&district.power_lines), 1.0, |wire| [wire.from, wire.to].map(|[x, y, _]| [x, y])),
            paths: Tiled::new(paths, 4.0, |path| path.points().collect::<Vec<_>>()),
            street_nodes: Tiled::new(street_nodes, 1.0, |node| [[node.x, node.y]]),
            points_of_interest: Tiled::new(city.points_of_interest.clone(), 1.0, |point| [[point.x, point.y]]),
            signal_posts: Tiled::new(signals.posts, 32.0, |post| [[post.x, post.y]]),
            ground_areas: Tiled::new(ground_areas(), 2.0, |area| area.outline.clone()),
            junctions: Junctions::new(&city.roads),
            bridge_ceiling: BridgeCeiling::new(&city.roads),
            road_painter: road_painter(&city),
            usage: CityUsage::new(&city),
            houses: HouseIndex::new(&city),
            clear_spots,
            view_corridors: around.view_corridors,
            skips_diameter_lamps: around.skips_diameter_lamps,
            draws_roof_caps: around.draws_roof_caps,
            roads,
            paint_tracks,
            city,
        })
    }

    pub fn roads_in(&self, tile: usize) -> impl DoubleEndedIterator<Item = &Road> + ExactSizeIterator + Clone {
        self.roads.get(tile).iter().map(|&road| &self.city.roads[road])
    }

    pub fn tram_in(&self, tile: usize) -> impl ExactSizeIterator<Item = &[f32]> + Clone {
        self.tram.get(tile).iter().map(|&line| &*self.city.tram[line])
    }

    pub fn rail_in(&self, tile: usize) -> impl ExactSizeIterator<Item = &[f32]> + Clone {
        self.rail.get(tile).iter().map(|&line| &*self.city.rail[line])
    }

    /// Трамвайные пути с большим запасом: под разметку.
    pub fn paint_tracks_in(&self, tile: usize) -> impl ExactSizeIterator<Item = &[f32]> + Clone {
        self.paint_tracks.get(tile).iter().map(|&line| &*self.city.tram[line])
    }

    pub fn passages_in(&self, tile: usize) -> impl ExactSizeIterator<Item = &Passage> + Clone {
        self.passages.get(tile).iter().map(|&passage| &self.city.passages[passage])
    }

    pub fn buildings_in(&self, tile: usize) -> Range<usize> {
        self.city.buildings.in_tile(Some(tile).filter(|&tile| tile < TILE_COUNT))
    }

    /// Плитка и восемь соседних, которые есть в городе.
    pub fn tiles_around(&self, tile: usize) -> impl Iterator<Item = usize> + use<> {
        const AROUND: [[isize; 2]; 9] = [[0, 0], [-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, -1], [-1, 1], [1, 1]];
        let neighbour = move |[column, row]: [isize; 2]| tile.checked_add_signed(column + row * TILE_COLUMNS as isize);
        AROUND.into_iter().filter_map(neighbour).filter(|&tile| tile < TILE_COUNT)
    }

    /// Кольца дома: внешнее первым, дальше дворы.
    pub fn rings_of(&self, building: usize) -> Vec<Vec<[f64; 2]>> {
        let buildings = &self.city.buildings;
        buildings.rings_of(building).map(|ring| buildings.points_of_ring(ring).map(|point| buildings.point(point)).collect()).collect()
    }

    /// Этот мост строит отдельная модель, плитка его пропускает.
    pub fn is_skipped_bridge(&self, road: &Road) -> bool {
        is_skipped_bridge(&self.city, road)
    }
}
