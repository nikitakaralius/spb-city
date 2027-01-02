//! Сглаживание высот дорог: данные округлены до 20 сантиметров, без этого машина скачет по ступенькам.

use std::collections::HashMap;

use crate::city::Road;
use crate::js;

/// Одна ступенька округления с запасом.
const HEIGHT_STEP: f64 = 0.201;

/// Узел сети: разброс высот, сколько дорог, проходящая насквозь и первая из сходящихся концами.
struct Node {
    min: f64,
    max: f64,
    count: usize,
    through: Option<(usize, usize)>,
    arm: Option<Arm>,
}

struct Arm {
    road: usize,
    at: usize,
    direction: [f64; 2],
    length: f64,
}

/// Короткая перемычка между улицами: накопленная длина по точкам.
struct Link {
    road: usize,
    distances: Vec<f64>,
}

struct Nodes(HashMap<[u32; 2], Node>);

fn key(road: &Road, index: usize) -> [u32; 2] {
    // ноль бывает со знаком, для узла это одно место
    [road.points[index * 2] + 0.0, road.points[index * 2 + 1] + 0.0].map(f32::to_bits)
}

impl Nodes {
    fn at(&self, road: &Road, index: usize) -> &Node {
        &self.0[&key(road, index)]
    }

    fn collect(roads: &[Road], profiles: &[usize]) -> Self {
        let mut nodes: HashMap<[u32; 2], Node> = HashMap::new();
        for road in profiles.iter().map(|&index| &roads[index]) {
            for i in 0..road.point_count() {
                let height = road.height(i);
                let node = nodes.entry(key(road, i)).or_insert(Node { min: height, max: height, count: 0, through: None, arm: None });
                node.min = js::min(node.min, height);
                node.max = js::max(node.max, height);
                node.count += 1;
            }
        }
        for road in roads.iter().filter(|road| road.heights.is_none() && road.class <= 5) {
            for i in 0..road.point_count() {
                if let Some(node) = nodes.get_mut(&key(road, i)).filter(|node| node.max <= HEIGHT_STEP) {
                    node.min = 0.0;
                    node.count += 1;
                }
            }
        }
        Self(nodes)
    }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    js::hypot(&[a[0] - b[0], a[1] - b[1]])
}

/// Сводит в узле высоты, которые отличаются не больше чем на ступеньку. Дороги на разных этажах не трогает.
fn weld_nodes(roads: &mut [Road], index: usize, nodes: &mut Nodes) {
    let last = roads[index].point_count() - 1;
    for j in 0..=last {
        let Some(node) = nodes.0.get_mut(&key(&roads[index], j)) else { continue };
        if node.count < 2 || node.max - node.min > HEIGHT_STEP {
            continue;
        }
        let height = if node.min == 0.0 { 0.0 } else { (node.min + node.max) / 2.0 };
        if let Some(heights) = &mut roads[index].heights {
            heights[j] = height as f32;
        }
        let road = &roads[index];
        if road.is_bridge || node.count != 2 {
            continue;
        }
        if j > 0 && j < last {
            node.through = Some((index, j));
        } else if road.curbs.is_empty() && road.height(j) >= 0.31 {
            join_arms(roads, index, j, node);
        }
    }
}

/// Сводит торцы двух дорог на приподнятом повороте: поперечное сечение делит угол пополам.
fn join_arms(roads: &mut [Road], index: usize, j: usize, node: &mut Node) {
    let road = &roads[index];
    let (here, next) = (road.point(j), road.point(if j > 0 { j - 1 } else { 1 }));
    let (dx, dy) = (next[0] - here[0], next[1] - here[1]);
    let length = js::hypot(&[dx, dy]);
    if length == 0.0 {
        return;
    }
    let direction = [dx / length, dy / length];
    let Some(other) = &node.arm else {
        node.arm = Some(Arm { road: index, at: j, direction, length });
        return;
    };
    if other.road == index || roads[other.road].width != road.width {
        return;
    }
    let (u, v) = (direction[0] - other.direction[0], direction[1] - other.direction[1]);
    let n = js::hypot(&[u, v]);
    // повёрнутый угол не должен достать до следующего сечения
    let inset = road.width / 2.0 * js::max(0.0, 1.0 - n * n / 4.0).sqrt();
    if n < 1.3 || js::min(length, other.length) <= inset {
        return;
    }
    let (other_road, other_at) = (other.road, other.at);
    roads[index].joins[usize::from(j > 0)] = Some(if j > 0 { [v / n, -u / n] } else { [-v / n, u / n] });
    roads[other_road].joins[usize::from(other_at > 0)] = Some(if other_at > 0 { [-v / n, u / n] } else { [v / n, -u / n] });
}

/// Перемычка, которая проваливается ниже обеих улиц.
fn sagging_link(road: &Road, nodes: &Nodes) -> Option<Vec<f64>> {
    let last = road.point_count() - 1;
    if road.is_bridge || last < 2 || nodes.at(road, 0).count < 2 || nodes.at(road, last).count < 2 {
        return None;
    }
    let lowest = (0..=last).fold(f64::INFINITY, |lowest, j| js::min(lowest, road.height(j)));
    if js::min(road.height(0), road.height(last)) - lowest <= HEIGHT_STEP || lowest <= 0.0 {
        return None;
    }
    let mut distances = vec![0.0];
    for j in 1..=last {
        if j < last && nodes.at(road, j).count > 1 {
            return None;
        }
        distances.push(distances[j - 1] + distance(road.point(j), road.point(j - 1)));
    }
    (distances[last] > 0.0 && distances[last] < 20.0).then_some(distances)
}

/// Сдвигает каждую точку к прямой между соседями, не больше чем на полступеньки и не круче 8%.
fn smooth_profile(road: &mut Road, nodes: &Nodes) {
    let Some(raw) = road.heights.clone() else { return };
    let raw: Vec<f64> = raw.into_iter().map(f64::from).collect();
    for j in 1..raw.len().max(1) - 1 {
        if raw[j] == 0.0 || nodes.at(road, j).count > 1 {
            continue;
        }
        let here = road.point(j);
        let (a, b) = (distance(here, road.point(j - 1)), distance(here, road.point(j + 1)));
        if a == 0.0 || b == 0.0 {
            continue;
        }
        let chord = (raw[j - 1] * b + raw[j + 1] * a) / (a + b);
        let target = raw[j] + 0.45 * (chord - raw[j]);
        let low = js::max(js::max(raw[j] - 0.1, raw[j - 1] - 0.08 * a), raw[j + 1] - 0.08 * b);
        let high = js::min(js::min(raw[j] + 0.1, raw[j - 1] + 0.08 * a), raw[j + 1] + 0.08 * b);
        let height = if low <= high { js::clamp(target, low, high) } else { js::clamp(chord, raw[j] - 0.1, raw[j] + 0.1) };
        if let Some(heights) = &mut road.heights {
            heights[j] = height as f32;
        }
    }
}

/// Перемычка повторяет уклон улицы, пока полосы перекрываются, дальше плавно переходит в свой.
fn follow_through_streets(roads: &mut [Road], link: &Link, nodes: &Nodes) {
    let last = link.distances.len() - 1;
    for j in 1..last {
        let road = &roads[link.road];
        let (start, end) = (road.height(0), road.height(last));
        let mut height = js::fround(start + (end - start) * link.distances[j] / link.distances[last]);
        for tip in [0, last] {
            let Some((through, k)) = nodes.at(road, tip).through else { continue };
            let street = &roads[through];
            let (here, corner) = (road.point(j), road.point(tip));
            let (dx, dy) = (here[0] - corner[0], here[1] - corner[1]);
            for i in [k - 1, k + 1] {
                let next = street.point(i);
                let (u, v) = (next[0] - corner[0], next[1] - corner[1]);
                let f = (dx * u + dy * v) / (u * u + v * v);
                if !(f > 0.0 && f <= 1.0) {
                    continue;
                }
                let lateral = js::hypot(&[dx - u * f, dy - v * f]);
                let weight = js::clamp(1.0 - (lateral - street.width / 2.0 - 1.7) / road.width, 0.0, 1.0);
                let tip_height = road.height(tip);
                height = js::fround(height + weight * (tip_height + f * (street.height(i) - tip_height) - height));
            }
        }
        if let Some(heights) = &mut roads[link.road].heights {
            heights[j] = height as f32;
        }
    }
}

/// Число и места точек не меняются: на них держатся маршруты, бортики и разметка.
pub(crate) fn smooth_roads(roads: &mut [Road]) {
    let has_profile =
        |road: &&Road| road.heights.is_some() && road.class < 6 && !road.has_own_deck && road.nevsky_half == 0 && road.track_lift == 0.0;
    let profiles: Vec<usize> = roads.iter().filter(has_profile).map(|road| road.index).collect();
    let mut nodes = Nodes::collect(roads, &profiles);
    let mut links = Vec::new();
    for index in profiles {
        weld_nodes(roads, index, &mut nodes);
        match sagging_link(&roads[index], &nodes) {
            Some(distances) => links.push(Link { road: index, distances }),
            None => smooth_profile(&mut roads[index], &nodes),
        }
    }
    for link in &links {
        follow_through_streets(roads, link, &nodes);
    }
}
