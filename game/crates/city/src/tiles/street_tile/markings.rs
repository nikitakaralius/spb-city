use shared::city::{TILE_SIZE, tile_index_at};
use shared::driving::controls::{crossing_gaps, is_on_road, paint_controls};
use shared::driving::posts::{PostGroup, PostKind, PostSite, Sidewalk, select_posts};
use shared::driving::signs::RoadSignFace;
use shared::driving::{CrossingSpan, Mark, MarkKind, StreetLayer};
use shared::js::{atan2, cos, hypot, sin};

use super::models::{StreetModel, StreetModels};
use super::site::Site;
use crate::geometry::roads::{is_near_track, lift_tracks_onto_bridges};
use crate::tiles::{TileMeshBuilder, YARD_CLEARINGS, is_on_bridge_approach};

/// Сколько единиц сетки земли в метре.
const GROUND_SCALE: f64 = 20.0;

/// Разметка улиц, светофоры и знаки. Столбы встают на тротуар, который уже есть в сетке земли.
pub(super) fn add_markings(ground: &TileMeshBuilder, decals: &mut TileMeshBuilder, site: &Site<'_>, models: &mut StreetModels) {
    let plan = site.plan;
    let [left, bottom] = site.origin;
    let tracks: Vec<Vec<[f64; 3]>> = lift_tracks_onto_bridges(site.roads.iter().copied(), plan.paint_tracks_in(site.tile))
        .into_iter()
        .map(|track| track.points)
        .collect();
    let sidewalk = Sidewalk::new(ground.positions(), &ground.indices, GROUND_SCALE);
    // соседние плитки должны видеть одни и те же места, поэтому дороги берутся у плитки самой точки
    let is_blocked = |x: f64, y: f64, height: f64| {
        tile_index_at(x, y).is_none_or(|owner| height > 0.3 || is_on_road(plan.roads_in(owner), x, y, height))
    };
    let curb = |span: CrossingSpan| {
        if span.height > 0.1 || !site.is_in_tile([span.x, span.y]) {
            return [-span.half_width, span.half_width];
        }
        sidewalk.crossing_width(CrossingSpan { x: span.x - left, y: span.y - bottom, ..span }, TILE_SIZE)
    };
    let layer = StreetLayer {
        roads: &site.roads,
        crossings: &crossing_gaps(site.roads.iter().copied()),
        tracks: &tracks,
        is_junction: &|x, y| plan.junctions.is_at(x, y),
        is_blocked: &is_blocked,
        curb: Some(&curb),
    };
    let mut paint = |mark: Mark<'_>| add_mark(decals, site, &mark);
    let mut posts = signal_posts(site, is_blocked);
    posts.extend(paint_controls(&layer, &mut paint));
    posts.extend(plan.road_painter.paint_tile(&layer, &mut paint));

    let is_allowed = |post: &PostSite| {
        let (at, [x, y]) = ([post.x, post.y], [post.x - left, post.y - bottom]);
        let is_wide = matches!(post.kind, PostKind::Sign(RoadSignFace::NoEntry | RoadSignFace::OneWay));
        sidewalk.contains(x, y)
            && (!is_wide || sidewalk.contains(x + 0.8 * cos(post.yaw), y + 0.8 * sin(post.yaw)))
            && !is_on_bridge_approach(at, 0.5)
            && !is_near_track(plan, site.tile, at, 1.75)
            && !site.hits.hits_square(at, 0.45)
            && (post.kind != PostKind::TrafficLight
                || !YARD_CLEARINGS.iter().any(|[x, y, radius]| hypot(&[at[0] - x, at[1] - y]) < *radius))
    };
    for post in select_posts(posts, |x, y| site.is_in_tile([x, y]), is_allowed) {
        models.add(site, StreetModel::Post(post.kind), [post.x, post.y], 0.15, post.yaw, post.phase);
    }
}

/// Светофоры стоят там, где их ждёт движение, но столб можно отодвинуть от дороги.
fn signal_posts(site: &Site<'_>, is_blocked: impl Fn(f64, f64, f64) -> bool) -> Vec<PostGroup> {
    let group = |post: &shared::traffic::SignalPost| {
        let [dx, dy] = post.direction;
        let option = |extra: f64| {
            let offset = post.side + extra;
            let (x, y) = (post.x + dy * offset, post.y - dx * offset);
            let site = PostSite { kind: PostKind::TrafficLight, x, y, height: post.height, yaw: atan2(-dx, dy), phase: post.phase };
            (!is_blocked(x, y, post.height)).then_some(site)
        };
        PostGroup::new([0.2, 0.7, 1.2].into_iter().filter_map(option).collect())
    };
    site.plan.signal_posts.in_tile(site.tile).filter_map(group).collect()
}

/// Кладёт пятно краски, если его начало в плитке.
fn add_mark(decals: &mut TileMeshBuilder, site: &Site<'_>, mark: &Mark<'_>) {
    const PAINT: i16 = 6;
    const LINE: i16 = 60;
    const CROSSING: i16 = 61;
    const UP: [f64; 3] = [0.0, 1.0, 0.0];
    const WHITE: [f64; 3] = [255.0; 3];
    let Mark { points, road, kind } = *mark;
    let start = if let MarkKind::Crossing { anchor, .. } = kind { anchor } else { [points[0][0], points[0][1]] };
    if !site.is_in_tile(start) {
        return;
    }
    let ceiling = site.plan.bridge_ceiling.as_ref().filter(|_| road.heights.is_some() && road.is_bridge && road.peak_height <= 2.7);
    let is_raised = road.heights.is_some();
    let first = decals.vertex_count() as u32;
    for (i, &[x, y, height]) in points.iter().enumerate() {
        let height = ceiling.map_or(height, |ceiling| ceiling.limit(x, y, height));
        let on_road = height + if is_raised { 0.1 } else { 0.05 };
        let (height, material, uv) = match kind {
            MarkKind::Crossing { across, is_yellow, .. } => {
                (height + if is_raised { 0.15 } else { 0.1 }, CROSSING, [f64::from(u8::from(is_yellow)), across[i]])
            }
            MarkKind::Solid(_) => (on_road + 0.05, LINE, [1.0, 0.5]),
            MarkKind::Dash(_) => (on_road, PAINT, [1.0, 0.5]),
            MarkKind::Arrow => (on_road, PAINT, [0.0, 0.5]),
        };
        decals.add_vertex(site.local([x, y], height), material, UP, WHITE, uv);
    }
    for i in 2..points.len() as u32 {
        decals.add_triangle(first, first + i - 1, first + i);
    }
}
