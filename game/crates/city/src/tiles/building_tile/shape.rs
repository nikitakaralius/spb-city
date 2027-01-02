use shared::geometry::Rgb;
use shared::js::round;
use shared::math::length2;
use shared::people::pick_at;

use crate::geometry::houses::{
    Canopy, EdgeSpan, House, NeighbourCover, NeighbourHouses, OrientedSize, OutlineMetrics, Ring, describe_canopy, entrance_edges,
    main_facade_edge, oriented_size, outbuilding_variant, outline_metrics, split_edge_by_cover, turret_corner, variant_palette,
};
use crate::geometry::wall_colors::ROOFS;
use crate::landmarks::summer_garden::is_in_summer_garden;
use crate::tiles::{CityPlan, RoadSegment};

/// Дома, вплотную стоящие к этому, и куски рёбер, которые они закрывают.
pub(super) struct Cover {
    pub neighbours: NeighbourCover,
    /// По кольцам и рёбрам.
    pub spans: Vec<Vec<Vec<EdgeSpan>>>,
    /// Закрыта ли большая часть ребра.
    is_covered: Vec<Vec<bool>>,
}

/// Всё, что нужно знать о доме до стен: стиль, цвета, навес, видимые части рёбер, угловая башня.
pub(super) struct Shape<'a> {
    pub house: House<'a>,
    pub rings: Vec<Ring>,
    /// Стиль, как на карте.
    pub style: u8,
    /// Стиль без разновидности с лепниной.
    pub base_style: u8,
    /// Стиль, каким рисуется стена.
    pub wall_style: u8,
    pub variant: u8,
    pub facade_kind: u8,
    pub roll: f64,
    pub base: f64,
    pub eave: f64,
    pub is_new_build: bool,
    pub oriented: Option<OrientedSize>,
    pub metrics: Option<OutlineMetrics>,
    pub canopy: Option<Canopy>,
    /// От какой высоты и до какой идёт стена: у навеса это его край.
    pub wall_span: [f64; 2],
    pub color: Rgb,
    pub firewall_color: Rgb,
    pub roof_color: Rgb,
    pub door_edges: Vec<usize>,
    pub cover: Option<Cover>,
    /// Ребро перед углом с башней.
    pub turret_edge: Option<usize>,
    pub main_edge: Option<usize>,
}

impl Cover {
    fn around(house: House<'_>, rings: &[Ring]) -> Self {
        let neighbours = NeighbourCover::around(house);
        let spans_of = |ring: &Ring| (0..ring.len()).map(|edge| split_edge_by_cover(&neighbours, ring, edge)).collect();
        let spans: Vec<Vec<Vec<EdgeSpan>>> = rings.iter().map(spans_of).collect();
        let covered_share =
            |spans: &Vec<EdgeSpan>| spans.iter().filter(|span| span.is_covered).fold(0.0, |sum, span| sum + (span.to - span.from));
        let is_covered = spans.iter().map(|ring| ring.iter().map(|edge| covered_share(edge) > 0.5).collect()).collect();
        Self { neighbours, spans, is_covered }
    }
}

/// Цвет стены, примыкавшей к снесённому соседу: штукатурка с оттенком дома.
fn firewall_color(color: Rgb, style: u8, roll: f64) -> Rgb {
    const PLASTER: [Rgb; 2] = [[204.0, 173.0, 120.0], [184.0, 168.0, 148.0]];
    let shade = (roll * 255.0).trunc() / 255.0;
    if (shade * 7.9) % 1.0 < 0.45 && style == 0 {
        return [166.0, 144.0, 126.0];
    }
    let tone = (shade * 6.1) % 1.0;
    [0, 1, 2].map(|i| round((color[i] * 0.25 + (PLASTER[0][i] * (1.0 - tone) + PLASTER[1][i] * tone) * 0.75) * 0.86))
}

impl<'a> Shape<'a> {
    pub fn new(plan: &'a CityPlan, number: usize, tile: usize, origin: [f64; 2], roads: &[RoadSegment], around: &NeighbourHouses) -> Self {
        let house = plan.house(number);
        let rings = house.rings();
        let style = house.style();
        let base_style = if style == 10 { 6 } else { style };
        let facade_kind = house.facade_kind();
        let roll = if facade_kind == 7 { house.encoded_series() } else { house.roll(1.0) };
        let (base, eave) = (house.base(), house.top());
        let is_new_build = house.is_new_build();
        let center_distance = length2(origin[0], origin[1]);

        let buildings = &plan.city.buildings;
        let has_variants = matches!(base_style, 4 | 5 | 7 | 9);
        let is_canopy = buildings.flags[number] & 2 != 0;
        let metrics = (has_variants || is_canopy).then(|| outline_metrics(&rings[0]));
        let canopy = metrics.as_ref().filter(|_| is_canopy).map(|metrics| describe_canopy(plan, house, &rings, tile, metrics));
        let mut variant = match &metrics {
            _ if canopy.is_some() => 6,
            Some(metrics) if base_style == 7 && !is_new_build => {
                outbuilding_variant(house, metrics, eave - base, roads, around, center_distance)
            }
            Some(metrics) if base_style != 7 => metrics.style_variant(base_style, eave - base, roll, center_distance, is_new_build),
            _ => 0,
        };
        let door_edges = match &metrics {
            Some(metrics) if variant != 0 && canopy.is_none() && !(buildings.no_shops[number] && is_new_build) => {
                entrance_edges(house, [base_style, variant], &rings[0], metrics, roads, around)
            }
            _ => vec![],
        };
        let mut wall_style = style;
        if base_style == 7 && variant == 8 {
            (variant, wall_style) = (2, 5);
        }
        if base_style == 7 && is_in_summer_garden(rings[0][0][0], rings[0][0][1]) {
            (variant, wall_style) = (0, 1);
        }
        if canopy.is_some() {
            wall_style = 7;
        }
        let tagged_color = house.tagged_wall_color();
        let color = if has_variants && tagged_color.is_none() {
            let palette = || variant_palette(if wall_style == 5 { 5 } else { base_style }, variant).or_else(|| variant_palette(7, 0));
            canopy.as_ref().map_or_else(|| *pick_at(palette().unwrap(), house.roll(2.0)), |canopy| canopy.color)
        } else {
            house.wall_color(base_style, roll, is_new_build)
        };

        let has_cover = matches!(base_style, 0 | 1 | 6) && !is_new_build && canopy.is_none() && base < 3.0;
        let cover = has_cover.then(|| Cover::around(house, &rings));
        let turret_edge = cover
            .as_ref()
            .and_then(|cover| turret_corner(house, &rings[0], eave - base, roads, |x, y| cover.neighbours.height_at(x, y) > 0.0));
        Self {
            house,
            style,
            base_style,
            wall_style,
            variant,
            facade_kind,
            roll,
            base,
            eave,
            is_new_build,
            oriented: matches!(facade_kind, 1..6).then(|| oriented_size(&rings[0])),
            metrics,
            wall_span: canopy.as_ref().map_or([base, eave], |canopy| [canopy.bottom, canopy.top]),
            canopy,
            color,
            firewall_color: if has_repainted_walls(plan, number) { color } else { firewall_color(color, base_style, roll) },
            roof_color: house.tagged_roof_color().unwrap_or_else(|| *pick_at(ROOFS, house.roll(7.0))),
            door_edges,
            cover,
            turret_edge,
            main_edge: matches!(base_style, 2 | 8).then(|| main_facade_edge(&rings[0], roads)).flatten(),
            rings,
        }
    }

    pub fn is_edge_covered(&self, ring: usize, edge: usize) -> bool {
        self.cover.as_ref().is_some_and(|cover| cover.is_covered[ring][edge])
    }

    /// Контуры с разрезами там, где стену закрывает соседний дом, и закрыт ли каждый кусок.
    pub fn rings_split_by_cover(&self) -> Option<(Vec<Ring>, Vec<Vec<bool>>)> {
        let cover = self.cover.as_ref()?;
        let split = |(ring, edges): (&Ring, &Vec<Vec<EdgeSpan>>)| {
            let pieces = edges.iter().enumerate().flat_map(|(i, spans)| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                spans.iter().map(move |span| ([a[0] + (b[0] - a[0]) * span.from, a[1] + (b[1] - a[1]) * span.from], span.is_covered))
            });
            pieces.unzip()
        };
        Some(self.rings.iter().zip(&cover.spans).map(split).unzip())
    }
}

/// Дом без магазинов, стены которого перекрашены вручную.
pub(super) fn has_repainted_walls(plan: &CityPlan, number: usize) -> bool {
    let buildings = &plan.city.buildings;
    buildings.no_shops[number] && usize::from(buildings.wall_color[number]) > plan.city.packed_palette_size
}
