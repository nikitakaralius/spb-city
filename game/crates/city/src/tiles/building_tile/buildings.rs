use shared::geometry::Rgb;
use shared::js::round;

use super::edge::{Edge, flags};
use super::loggias::add_loggias;
use super::relief::add_relief;
use super::shape::Shape;
use super::walls::WallWriter;
use crate::facades;
use crate::geometry::clip::{Operation, Path, Polygon, clip_to_polygons, to_path};
use crate::geometry::fill_polygon;
use crate::geometry::houses::{CanopyKind, NeighbourHouses, Ring, RoofParts, RoofPlan, add_canopy_supports, add_roof, add_soffit};
use crate::tiles::{CityPlan, RoadSegment, TileMeshBuilder, tile_origin};

/// Плитка, на которой строятся дома.
pub(super) struct Site<'a> {
    pub plan: &'a CityPlan,
    pub tile: usize,
    pub roads: &'a [RoadSegment],
}

/// Все дома плитки: стены по рёбрам, навесы, крыши. Возвращает высоту самой верхней точки.
pub(super) fn add_buildings(mesh: &mut TileMeshBuilder, parts: &mut RoofParts, site: &Site<'_>) -> f64 {
    let (plan, tile) = (site.plan, site.tile);
    let origin = tile_origin(tile);
    let around = NeighbourHouses::in_tile(plan, tile);
    let mut top = 5.0_f64;
    for number in plan.buildings_in(tile) {
        let house = plan.house(number);
        if house.top() <= house.base() {
            continue;
        }
        let shape = Shape::new(plan, number, tile, origin, site.roads, &around);
        top = top.max(shape.eave + house.roof_rise());
        top = top.max(add_walls(mesh, site, &shape, origin));

        if let (Some(canopy), Some(metrics)) = (&shape.canopy, &shape.metrics) {
            add_canopy_supports(mesh, &shape.rings, canopy, metrics, origin);
            let polygons = outlines(&shape.rings, origin);
            let is_lit = canopy.kind == CanopyKind::FuelStation;
            add_soffit(mesh, &polygons, canopy.bottom, if is_lit { [226.0, 228.0, 226.0] } else { [150.0, 152.0, 152.0] });
            if house.roof_shape() < 2 {
                add_flat_top(mesh, &polygons, canopy.top);
                continue;
            }
        }
        if number >= plan.city.buildings.packed_count && shape.base > 3.0 {
            add_soffit(mesh, &outlines(&shape.rings, origin), shape.base, [150.0, 148.0, 144.0]);
        }
        let split = shape.rings_split_by_cover();
        let (split_rings, firewalls) = split.as_ref().map_or((&shape.rings, None), |(rings, covered)| (rings, Some(covered.as_slice())));
        let roof = RoofPlan {
            house,
            rings: &shape.rings,
            split_rings,
            firewalls,
            firewall_color: shape.firewall_color,
            eave: shape.wall_span[1],
            origin,
        };
        add_roof(mesh, parts, roof);
    }
    top
}

/// Проём арки на ребре: место вдоль ребра и ширина одним числом, 0: арки нет. Рёбра считаются по всем кольцам подряд.
fn doorway_code(shape: &Shape<'_>, edge: usize) -> u32 {
    let arch = shape.house.arches().iter().rfind(|arch| arch.edge == edge);
    arch.map_or(0, |arch| round(arch.offset * 5.0) as u32 * 2 + u32::from(arch.is_narrow) + 1)
}

/// Стены дома с балконами и украшениями, возвращает высоту самого верхнего из них.
fn add_walls(mesh: &mut TileMeshBuilder, site: &Site<'_>, shape: &Shape<'_>, origin: [f64; 2]) -> f64 {
    let Site { plan, tile, roads } = *site;
    let facade = facades::of_house(plan, shape.house.number);
    let walls = WallWriter { shape, origin };
    let mut top = f64::NEG_INFINITY;
    let mut counted = 0;
    for (ring_number, ring) in shape.rings.iter().enumerate() {
        for number in 0..ring.len() {
            let doorway = doorway_code(shape, counted);
            counted += 1;
            let Some(edge) = Edge::new(plan, shape, ring_number, number, doorway, roads) else { continue };
            let own_facade = facade.as_ref().filter(|facade| edge.is_outer() && facade.covers(number));
            if let Some(facade) = own_facade {
                top = top.max(facade.draw_from(number, mesh, origin, shape.eave).unwrap_or(top));
                if !facade.keeps_wall() {
                    continue;
                }
            }
            let is_shop_front = edge.flags & flags::SHOP_FRONT != 0;
            let spans = shape.cover.as_ref().map_or(&[][..], |cover| &cover.spans[ring_number][number]);
            if spans.len() > 1 && !is_shop_front && edge.arch == 0 {
                walls.add_split(mesh, &edge, spans);
                continue;
            }
            if own_facade.is_none() {
                walls.add_main(mesh, &edge);
            }
            if shape.facade_kind > 2 && edge.is_outer() && !edge.is_end_wall && shape.base < 1.0 && edge.width > 5.4 {
                add_loggias(mesh, plan, tile, shape, &edge, &walls);
            }
            if !edge.is_outer() || !is_shop_front || shape.is_new_build || shape.facade_kind != 0 || shape.canopy.is_some() {
                continue;
            }
            let is_next_edge_drawn = facade.as_ref().is_some_and(|facade| facade.covers((number + 1) % ring.len()));
            top = top.max(add_relief(mesh, shape, &edge, &walls, roads, is_next_edge_drawn).unwrap_or(top));
        }
    }
    top
}

fn outlines(rings: &[Ring], origin: [f64; 2]) -> Vec<Polygon> {
    let paths: Vec<Path> = rings.iter().map(|ring| to_path(ring.iter().copied(), origin)).collect();
    clip_to_polygons(Operation::Union, &paths, &[])
}

fn add_flat_top(mesh: &mut TileMeshBuilder, polygons: &[Polygon], height: f64) {
    const ROOFING: Rgb = [150.0, 154.0, 156.0];
    for polygon in polygons {
        fill_polygon(mesh, polygon, |mesh, x, y| mesh.add_vertex([x, height, -y], 9, [0.0, 1.0, 0.0], ROOFING, [0.0; 2]));
    }
}
