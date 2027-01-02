use shared::city::Road;
use shared::js::max;

use super::site::Site;
use crate::geometry::clip::{Ends, Path, Point, offset_paths};
use crate::geometry::roads::TrackLine;

/// Ширина полотна трамвая.
const TRACK_BED: f64 = 3.7;

/// Линии по ширине дороги.
#[derive(Default)]
struct Cuts(Vec<(f64, Vec<Path>)>);

impl Cuts {
    /// Линия из одной точки не нужна.
    fn add(&mut self, width: f64, line: &mut Path) {
        let line = std::mem::take(line);
        if line.len() < 2 {
            return;
        }
        match self.0.iter_mut().find(|(known, _)| *known == width) {
            Some((_, lines)) => lines.push(line),
            None => self.0.push((width, vec![line])),
        }
    }

    /// Сначала целые ширины по возрастанию, дальше остальные, как встретились: от порядка зависит, как сойдутся углы.
    fn ordered(self) -> impl Iterator<Item = (f64, Vec<Path>)> {
        let (mut whole, rest): (Vec<_>, Vec<_>) = self.0.into_iter().partition(|(width, _)| width.fract() == 0.0);
        whole.sort_by(|a, b| a.0.total_cmp(&b.0));
        whole.into_iter().chain(rest)
    }
}

/// Контуры проезжей части и трамвайных путей, только куски, лежащие на земле.
pub(super) fn outline_roads(site: &Site<'_>, tracks: &[TrackLine]) -> Vec<Path> {
    let point_at = |x: f64, y: f64| Point::from_meters([x - site.origin[0], y - site.origin[1]]);
    let mut cuts = Cuts::default();
    for track in tracks {
        let mut line = vec![];
        for &[x, y, height] in &track.points {
            if height < 0.6 {
                line.push(point_at(x, y));
            } else {
                cuts.add(TRACK_BED, &mut line);
            }
        }
        cuts.add(TRACK_BED, &mut line);
    }
    for road in &site.roads {
        cut_road(&mut cuts, road, point_at);
    }
    cuts.ordered().flat_map(|(width, lines)| offset_paths(&lines, width / 2.0, Ends::Round)).collect()
}

fn cut_road(cuts: &mut Cuts, road: &Road, point_at: impl Fn(f64, f64) -> Point) {
    let count = road.point_count();
    let peak = (0..count).map(|i| road.height(i)).fold(0.0, max);
    let limit = match road.is_bridge {
        true if road.is_over_water && peak < 4.0 => 9.0,
        true => 0.6,
        false => 1.0,
    };
    // где дорога отрывается от земли
    let crossing = |from: usize, to: usize| {
        let share = (limit - road.height(from)) / (road.height(to) - road.height(from));
        let (a, b) = (road.point(from), road.point(to));
        point_at(a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share)
    };
    let mut line = vec![];
    for i in 0..count {
        if road.height(i) >= limit {
            cuts.add(road.width, &mut line);
            continue;
        }
        if i > 0 && road.height(i - 1) >= limit && line.is_empty() {
            line.push(crossing(i, i - 1));
        }
        let [x, y] = road.point(i);
        line.push(point_at(x, y));
        if i + 1 < count && road.height(i + 1) >= limit {
            line.push(crossing(i, i + 1));
        }
    }
    cuts.add(road.width, &mut line);
}
