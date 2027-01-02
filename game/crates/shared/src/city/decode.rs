//! Сборка города из пакета. Порядок правок важен: поздние опираются на ранние.

use std::collections::HashMap;

use indexmap::IndexMap;

use super::arches::{ArchIndex, attach_passages, merge_corner_arches, split_edges_between_arches};
use super::building_fixes::{
    apply_building_overrides, fix_shops_and_styles, flatten_roof_bases, flatten_wrong_buildings, paint_buildings, patch_district_building,
    restyle_avenue_houses,
};
use super::buildings::{Buildings, Passage, read_passages};
use super::cut_passages::cut_passages_through_buildings;
use super::layers::{
    GreenPolygon, Path, PointOfInterest, StreetNode, WaterLine, WaterPolygon, read_greens, read_paths, read_points_of_interest,
    read_street_nodes, read_water, read_water_lines,
};
use super::pack::{BadPack, Pack};
use super::road_fixes::fix_roads_and_water;
use super::road_profiles::apply_road_profiles;
use super::roads::{Road, read_roads, read_tracks};
use crate::driving::rules::attach_rules;
use crate::driving::smoothing::smooth_roads;
use crate::geometry::Rgb;
use crate::js;
use crate::landmarks::nevsky_bridge::add_bridge_roads;

/// Город целиком.
#[derive(Clone, Debug, Default)]
pub struct City {
    pub buildings: Buildings,
    /// Цвета стен и крыш, у домов номера с единицы.
    pub palette: Vec<Rgb>,
    /// Сколько цветов было в пакете: дальше идут цвета ручных правок.
    pub packed_palette_size: usize,
    pub passages: Vec<Passage>,
    pub arch_index: ArchIndex,
    pub roads: Vec<Road>,
    /// Трамвайные пути: точки подряд.
    pub tram: Vec<Vec<f32>>,
    pub rail: Vec<Vec<f32>>,
    /// Вода по номерам плиток.
    pub water: IndexMap<usize, Vec<WaterPolygon>>,
    pub water_lines: Vec<WaterLine>,
    pub street_nodes: Vec<StreetNode>,
    pub points_of_interest: Vec<PointOfInterest>,
    /// Зелень и площади по номерам плиток.
    pub greens: IndexMap<usize, Vec<GreenPolygon>>,
    pub paths: Vec<Path>,
    /// Названия улиц, рек и домов.
    pub names: Vec<String>,
    /// Номера домов.
    pub house_numbers: Vec<String>,
}

impl City {
    /// Город из `city.bin` и `routes.json` со всеми правками, готовый к игре.
    pub fn open(map: &[u8], routes: &[u8]) -> Result<Self, BadPack> {
        let mut city = Self::decode(map, routes)?;
        patch_district_building(&mut city.buildings);
        flatten_wrong_buildings(&mut city.buildings);
        city.tighten();
        Ok(city)
    }

    /// Отдаёт запас, с которым росли списки: это треть города, а на странице у каждого воркера он свой.
    fn tighten(&mut self) {
        self.buildings.tighten();
        self.arch_index.tighten();
        self.roads.shrink_to_fit();
        for road in &mut self.roads {
            road.points.shrink_to_fit();
            road.heights.iter_mut().for_each(Vec::shrink_to_fit);
            road.rules.iter_mut().for_each(|rules| rules.nodes.shrink_to_fit());
            road.curbs.shrink_to_fit();
            road.controls.crossings.shrink_to_fit();
            road.controls.signs.shrink_to_fit();
            road.controls.signals.shrink_to_fit();
        }
        for water in self.water.values_mut().flatten() {
            water.outline.shrink_to_fit();
            water.bank_kinds.shrink_to_fit();
        }
        self.greens.values_mut().flatten().for_each(|green| green.outline.shrink_to_fit());
        self.water_lines.iter_mut().for_each(|line| line.points.shrink_to_fit());
        self.paths.iter_mut().for_each(|path| path.points.shrink_to_fit());
        self.tram.iter_mut().chain(&mut self.rail).for_each(Vec::shrink_to_fit);
        self.street_nodes.shrink_to_fit();
        self.names.shrink_to_fit();
        self.house_numbers.shrink_to_fit();
    }

    /// То же без двух последних правок домов: так отвечает `decodeCity` старой игры.
    pub fn decode(map: &[u8], routes: &[u8]) -> Result<Self, BadPack> {
        let pack = Pack::open(map)?;
        let mut palette = pack.header.pal.clone();
        let names = pack.lines("names");
        let (mut buildings, arch_index) = decode_buildings(&pack, &mut palette, &names);
        let mut passages = read_passages(&pack);
        attach_passages(&arch_index, &mut passages);
        cut_passages_through_buildings(&mut buildings);
        let mut roads = read_roads(&pack);
        let mut water = read_water(&pack);
        fix_roads_and_water(&mut roads, &mut water);
        patch_broken_roads(&mut roads);
        add_bridge_roads(&mut roads, &names);
        apply_road_profiles(&mut roads, &mut buildings);
        attach_rules(&mut roads, routes)?;
        flag_short_wide_roads(&mut roads);
        smooth_roads(&mut roads);
        Ok(Self {
            buildings,
            packed_palette_size: pack.header.pal.len(),
            palette,
            passages,
            arch_index,
            roads,
            tram: read_tracks(&pack, "g_tr", pack.header.tram),
            rail: read_tracks(&pack, "g_rl", pack.header.rail),
            water,
            water_lines: read_water_lines(&pack),
            street_nodes: read_street_nodes(&pack),
            points_of_interest: read_points_of_interest(&pack),
            greens: read_greens(&pack),
            paths: read_paths(&pack),
            names,
            house_numbers: pack.lines("nums"),
        })
    }

    /// Название дороги, реки или улицы по номеру с единицы.
    pub fn name(&self, index: usize) -> &str {
        index.checked_sub(1).and_then(|index| self.names.get(index)).map_or("", String::as_str)
    }

    /// Номер улицы с единицы, 0: такой нет.
    pub fn name_index(&self, name: &str) -> usize {
        self.names.iter().position(|entry| entry == name).map_or(0, |index| index + 1)
    }
}

fn decode_buildings(pack: &Pack<'_>, palette: &mut Vec<Rgb>, names: &[String]) -> (Buildings, ArchIndex) {
    let mut buildings = Buildings::read(pack);
    flatten_roof_bases(&mut buildings);
    fix_shops_and_styles(&mut buildings);
    paint_buildings(&mut buildings, palette);
    apply_building_overrides(&mut buildings, palette);
    buildings.read_tiles(pack);
    buildings.read_arches(pack);
    merge_corner_arches(&mut buildings);
    split_edges_between_arches(&mut buildings);
    let arch_index = ArchIndex::new(&buildings);
    buildings.read_names(pack);
    buildings.read_addresses(pack);
    restyle_avenue_houses(&mut buildings, names);
    (buildings, arch_index)
}

/// Концы и высоты двух дорог, поправленные вручную.
fn patch_broken_roads(roads: &mut [Road]) {
    const ENDS: [(usize, [f64; 4]); 2] = [(0, [-13333.0, -14216.4, -13334.0, -14216.6]), (16, [-13378.5, -14222.4, -13379.5, -14222.6])];
    for (start, coords) in ENDS {
        for (point, fixed) in roads[997].points[start..start + 4].iter_mut().zip(coords) {
            *point = fixed as f32;
        }
    }
    for road in [997, 1620] {
        roads[road].heights.iter_mut().flatten().for_each(|height| *height = 5.7);
    }
}

/// Помечает короткие сети широких дорог: проспектами они не считаются.
fn flag_short_wide_roads(roads: &mut [Road]) {
    fn root(parents: &HashMap<[i64; 2], [i64; 2]>, mut node: [i64; 2]) -> [i64; 2] {
        while let Some(&parent) = parents.get(&node).filter(|&&parent| parent != node) {
            node = parent;
        }
        node
    }
    let key = |point: [f64; 2]| point.map(|v| js::round(v * 2.0) as i64);
    let wide: Vec<usize> = roads.iter().filter(|road| (1..3).contains(&road.class) && road.width >= 10.0).map(|road| road.index).collect();
    let mut parents = HashMap::new();
    for &index in &wide {
        let start = root(&parents, key(roads[index].first_point()));
        let end = root(&parents, key(roads[index].last_point()));
        parents.insert(start, end);
        parents.entry(end).or_insert(end);
    }
    let roots: Vec<[i64; 2]> = wide.iter().map(|&index| root(&parents, key(roads[index].first_point()))).collect();
    let mut lengths: HashMap<[i64; 2], f64> = HashMap::new();
    for (&index, root) in wide.iter().zip(&roots) {
        *lengths.entry(*root).or_default() += roads[index].length();
    }
    for (&index, root) in wide.iter().zip(&roots) {
        roads[index].is_short_network = lengths[root] < 260.0;
    }
}
