//! Разрезает многоугольник с дырами на треугольники. Перенос earcut, порядок треугольников тот же.

use std::cmp::Ordering;
use std::collections::HashSet;

use shared::js::{int32, max, min};

/// Сколько рёбер кольца накрывает один блок поиска мостика.
const EDGES_PER_BLOCK: usize = 16;

/// Вершина кольца. Вторая пара связей идёт по порядку клеток.
#[derive(Clone, Copy, Debug)]
struct Node {
    point: u32,
    x: f64,
    y: f64,
    previous: usize,
    next: usize,
    /// Клетка на кривой Мортона, а пока ищутся мостики к дырам, номер блока.
    z: i32,
    previous_z: Option<usize>,
    next_z: Option<usize>,
}

/// Рамка вокруг нескольких рёбер внешнего кольца.
struct Block {
    low: [f64; 2],
    high: [f64; 2],
    start: usize,
    stop: usize,
}

#[derive(Default)]
struct Rings {
    nodes: Vec<Node>,
    /// Дыры из одной точки: их нельзя выбрасывать при чистке кольца.
    lone_points: HashSet<usize>,
    blocks: Vec<Block>,
    is_bridging: bool,
    has_filtered: bool,
    halves: Vec<usize>,
    triangles: Vec<u32>,
}

/// Клетки для быстрого поиска соседей, нужны только большим контурам.
#[derive(Clone, Copy)]
struct Cells {
    x: f64,
    y: f64,
    scale: f64,
}

/// Номера точек по три на треугольник. `holes`: с какой точки начинается каждая дыра.
pub fn triangulate(points: &[[f64; 2]], holes: &[usize]) -> Vec<u32> {
    let outer_end = holes.first().copied().unwrap_or(points.len());
    let mut rings = Rings::default();
    let Some(mut outer) = rings.link_ring(points, 0..outer_end, true) else { return vec![] };
    if rings.nodes[outer].next == rings.nodes[outer].previous {
        return vec![];
    }
    if !holes.is_empty() {
        outer = rings.join_holes(points, holes, outer);
    }
    let cells = if points.len() > 80 { Cells::around(&points[..outer_end]) } else { None };
    rings.cut_ears(outer, cells);
    while let Some(half) = rings.halves.pop() {
        rings.cut_ears(half, cells);
    }
    rings.triangles
}

impl Cells {
    fn around(points: &[[f64; 2]]) -> Option<Self> {
        let first = points[0];
        let (low, high) = points[1..].iter().fold((first, first), |(low, high), &[x, y]| {
            (
                [if x < low[0] { x } else { low[0] }, if y < low[1] { y } else { low[1] }],
                [if x > high[0] { x } else { high[0] }, if y > high[1] { y } else { high[1] }],
            )
        });
        let size = max(high[0] - low[0], high[1] - low[1]);
        (size != 0.0).then(|| Self { x: low[0], y: low[1], scale: 32767.0 / size })
    }

    fn cell_of(self, x: f64, y: f64) -> i32 {
        let spread = |v: i32| {
            let v = (v | (v << 8)) & 0x00ff_00ff;
            let v = (v | (v << 4)) & 0x0f0f_0f0f;
            let v = (v | (v << 2)) & 0x3333_3333;
            (v | (v << 1)) & 0x5555_5555
        };
        spread(int32((x - self.x) * self.scale)) | (spread(int32((y - self.y) * self.scale)) << 1)
    }
}

fn corner(a: &Node, b: &Node, c: &Node) -> f64 {
    (b.y - a.y) * (c.x - b.x) - (b.x - a.x) * (c.y - b.y)
}

fn is_same_place(a: &Node, b: &Node) -> bool {
    a.x == b.x && a.y == b.y
}

fn is_in_triangle([ax, ay]: [f64; 2], [bx, by]: [f64; 2], [cx, cy]: [f64; 2], x: f64, y: f64) -> bool {
    (cx - x) * (ay - y) >= (ax - x) * (cy - y) && (ax - x) * (by - y) >= (bx - x) * (ay - y) && (bx - x) * (cy - y) >= (cx - x) * (by - y)
}

fn is_between(a: &Node, b: &Node, c: &Node) -> bool {
    b.x <= max(a.x, c.x) && b.x >= min(a.x, c.x) && b.y <= max(a.y, c.y) && b.y >= min(a.y, c.y)
}

/// Отрезки пересекаются крест-накрест.
fn do_cross(a: &Node, b: &Node, c: &Node, d: &Node) -> bool {
    let (d1, d2, d3, d4) = (corner(a, b, c), corner(a, b, d), corner(c, d, a), corner(c, d, b));
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

fn do_touch(a: &Node, b: &Node, c: &Node, d: &Node) -> bool {
    (corner(a, b, c) == 0.0 && is_between(a, c, b))
        || (corner(a, b, d) == 0.0 && is_between(a, d, b))
        || (corner(c, d, a) == 0.0 && is_between(c, a, d))
        || (corner(c, d, b) == 0.0 && is_between(c, b, d))
}

impl Rings {
    fn previous(&self, node: usize) -> &Node {
        &self.nodes[self.nodes[node].previous]
    }

    fn next(&self, node: usize) -> &Node {
        &self.nodes[self.nodes[node].next]
    }

    fn corner_at(&self, node: usize) -> f64 {
        corner(self.previous(node), &self.nodes[node], self.next(node))
    }

    fn link_ring(&mut self, points: &[[f64; 2]], range: std::ops::Range<usize>, is_clockwise: bool) -> Option<usize> {
        let ring = &points[range.clone()];
        let origin = ring.first()?[1];
        let mut area = 0.0;
        let mut last = ring[ring.len() - 1];
        for &point in ring {
            area += (last[0] - point[0]) * (point[1] - origin + (last[1] - origin));
            last = point;
        }
        let mut end = None;
        if is_clockwise == (area > 0.0) {
            for i in range {
                end = Some(self.insert(i, points[i], end));
            }
        } else {
            for i in range.rev() {
                end = Some(self.insert(i, points[i], end));
            }
        }
        let end = end?;
        if is_same_place(&self.nodes[end], self.next(end)) {
            self.remove(end);
            return Some(self.nodes[end].next);
        }
        Some(end)
    }

    fn insert(&mut self, point: usize, [x, y]: [f64; 2], after: Option<usize>) -> usize {
        let new = self.nodes.len();
        let (previous, next) = after.map_or((new, new), |after| (after, self.nodes[after].next));
        self.nodes.push(Node { point: point as u32, x, y, previous, next, z: 0, previous_z: None, next_z: None });
        self.nodes[next].previous = new;
        self.nodes[previous].next = new;
        new
    }

    fn remove(&mut self, node: usize) {
        let Node { previous, next, previous_z, next_z, .. } = self.nodes[node];
        self.nodes[next].previous = previous;
        self.nodes[previous].next = next;
        if let Some(before) = previous_z {
            self.nodes[before].next_z = next_z;
        }
        if let Some(after) = next_z {
            self.nodes[after].previous_z = previous_z;
        }
        if self.is_bridging {
            let Node { x, y, .. } = self.nodes[next];
            let block = &mut self.blocks[self.nodes[previous].z as usize];
            for (axis, v) in [x, y].into_iter().enumerate() {
                if v < block.low[axis] {
                    block.low[axis] = v;
                }
                if v > block.high[axis] {
                    block.high[axis] = v;
                }
            }
        }
    }

    /// Убирает повторы и точки на прямых от `start` до `end`.
    fn filter(&mut self, start: usize, end: Option<usize>) -> usize {
        let mut end = end.unwrap_or(start);
        let is_full_pass = end == start;
        let mut node = start;
        loop {
            let mut again = false;
            let Node { next, previous, .. } = self.nodes[node];
            let is_spare = node != next
                && !self.lone_points.contains(&node)
                && (is_same_place(&self.nodes[node], &self.nodes[next]) || self.corner_at(node) == 0.0);
            if is_spare {
                if is_full_pass || node == end {
                    end = previous;
                }
                self.has_filtered = true;
                self.remove(node);
                node = previous;
                again = true;
            } else if is_full_pass || node != end {
                node = next;
                again = !is_full_pass;
            }
            if !again && node == end {
                return end;
            }
        }
    }

    /// Отрезает уши, пока кольцо не кончится.
    fn cut_ears(&mut self, mut ear: usize, cells: Option<Cells>) {
        if let Some(cells) = cells {
            self.index_cells(ear, cells);
        }
        let mut stop = ear;
        let mut is_cured = false;
        let mut is_convex = cells.is_some() && self.is_convex(ear);
        while self.nodes[ear].previous != self.nodes[ear].next {
            let Node { previous, next, point, .. } = self.nodes[ear];
            if self.corner_at(ear) < 0.0 && (is_convex || self.is_ear(ear, cells)) {
                self.triangles.extend([self.nodes[previous].point, point, self.nodes[next].point]);
                self.remove(ear);
                ear = next;
                stop = next;
                continue;
            }
            is_convex = false;
            ear = next;
            if ear == stop {
                self.has_filtered = false;
                ear = self.filter(ear, None);
                if self.has_filtered {
                    stop = ear;
                } else if !is_cured {
                    ear = self.cure_crossings(ear);
                    stop = ear;
                    is_cured = true;
                } else {
                    self.split_in_halves(ear);
                    return;
                }
            }
        }
    }

    fn is_convex(&self, start: usize) -> bool {
        let mut node = start;
        loop {
            if self.corner_at(node) >= 0.0 {
                return false;
            }
            node = self.nodes[node].next;
            if node == start {
                return true;
            }
        }
    }

    /// Внутри треугольника уха нет других вершин.
    fn is_ear(&self, ear: usize, cells: Option<Cells>) -> bool {
        let Node { previous, next, previous_z, next_z, .. } = self.nodes[ear];
        let place = |node: usize| [self.nodes[node].x, self.nodes[node].y];
        let (a, b, c) = (place(previous), place(ear), place(next));
        let low = [0, 1].map(|axis| min(a[axis], min(b[axis], c[axis])));
        let high = [0, 1].map(|axis| max(a[axis], max(b[axis], c[axis])));
        let is_blocking = |number: usize| {
            let node = &self.nodes[number];
            node.x >= low[0]
                && node.x <= high[0]
                && node.y >= low[1]
                && node.y <= high[1]
                && !(a[0] == node.x && a[1] == node.y)
                && is_in_triangle(a, b, c, node.x, node.y)
                && self.corner_at(number) >= 0.0
        };
        let Some(cells) = cells else {
            let mut node = self.nodes[next].next;
            while node != previous {
                if is_blocking(node) {
                    return false;
                }
                node = self.nodes[node].next;
            }
            return true;
        };
        let (lowest, highest) = (cells.cell_of(low[0], low[1]), cells.cell_of(high[0], high[1]));
        let mut lower = previous_z;
        while let Some(node) = lower.filter(|&node| self.nodes[node].z >= lowest) {
            if node != next && is_blocking(node) {
                return false;
            }
            lower = self.nodes[node].previous_z;
        }
        let mut upper = next_z;
        while let Some(node) = upper.filter(|&node| self.nodes[node].z <= highest) {
            if node != next && is_blocking(node) {
                return false;
            }
            upper = self.nodes[node].next_z;
        }
        true
    }

    fn cure_crossings(&mut self, mut start: usize) -> usize {
        let mut node = start;
        let mut is_cured = false;
        loop {
            let Node { previous: a, next, point, .. } = self.nodes[node];
            let b = self.nodes[next].next;
            let do_cross = do_cross(&self.nodes[a], &self.nodes[node], &self.nodes[next], &self.nodes[b]);
            if do_cross && self.looks_inside(a, b) && self.looks_inside(b, a) {
                self.triangles.extend([self.nodes[a].point, point, self.nodes[b].point]);
                self.remove(node);
                self.remove(next);
                node = b;
                start = b;
                is_cured = true;
            }
            node = self.nodes[node].next;
            if node == start {
                break;
            }
        }
        if is_cured { self.filter(node, None) } else { node }
    }

    /// Режет кольцо по первой годной диагонали.
    fn split_in_halves(&mut self, start: usize) {
        let mut a = start;
        loop {
            let mut b = self.nodes[self.nodes[a].next].next;
            while b != self.nodes[a].previous {
                if self.nodes[a].point != self.nodes[b].point && self.is_diagonal(a, b) {
                    let c = self.split(a, b);
                    let a = self.filter(a, Some(self.nodes[a].next));
                    let c = self.filter(c, Some(self.nodes[c].next));
                    self.halves.extend([c, a]);
                    return;
                }
                b = self.nodes[b].next;
            }
            a = self.nodes[a].next;
            if a == start {
                return;
            }
        }
    }

    /// Присоединяет все дыры к внешнему кольцу.
    fn join_holes(&mut self, points: &[[f64; 2]], holes: &[usize], mut outer: usize) -> usize {
        let mut queue: Vec<usize> = Vec::new();
        for (i, &start) in holes.iter().enumerate() {
            let end = holes.get(i + 1).copied().unwrap_or(points.len());
            let Some(ring) = self.link_ring(points, start..end, false) else { continue };
            if ring == self.nodes[ring].next {
                self.lone_points.insert(ring);
            }
            let hole = self.leftmost(ring);
            let at = queue.iter().rposition(|&other| self.compare_holes(other, hole) != Ordering::Greater).map_or(0, |at| at + 1);
            queue.insert(at, hole);
        }
        self.add_blocks(outer, outer);
        self.is_bridging = true;
        for hole in queue {
            outer = self.join_hole(hole, outer);
        }
        self.is_bridging = false;
        self.filter(outer, None)
    }

    fn compare_holes(&self, a: usize, b: usize) -> Ordering {
        let slope = |node: usize| {
            let (here, next) = (&self.nodes[node], self.next(node));
            (next.y - here.y) / (next.x - here.x)
        };
        let (at_a, at_b) = (&self.nodes[a], &self.nodes[b]);
        let order = |difference: f64| difference.partial_cmp(&0.0).unwrap_or(Ordering::Equal);
        order(at_a.x - at_b.x).then(order(at_a.y - at_b.y)).then(order(slope(a) - slope(b)))
    }

    fn join_hole(&mut self, hole: usize, outer: usize) -> usize {
        let Some(bridge) = self.find_bridge(hole, outer) else { return outer };
        let back = self.split(bridge, hole);
        let after = self.nodes[self.nodes[back].next].next;
        self.add_blocks(bridge, after);
        self.filter(self.nodes[back].previous, Some(back));
        let (before, at, hole) = (self.previous(bridge), &self.nodes[bridge], &self.nodes[hole]);
        let is_folded = corner(before, at, hole) == 0.0 && (before.x - at.x) * (hole.x - at.x) + (before.y - at.y) * (hole.y - at.y) < 0.0;
        if is_folded { bridge } else { self.filter(bridge, Some(self.nodes[bridge].next)) }
    }

    /// Разбивает участок внешнего кольца на блоки с рамками.
    fn add_blocks(&mut self, start: usize, stop: usize) {
        let mut node = start;
        loop {
            let Node { x, y, .. } = self.nodes[node];
            let (number, first) = (self.blocks.len(), node);
            let (mut low, mut high) = ([x, y], [x, y]);
            for _ in 0..EDGES_PER_BLOCK {
                self.nodes[node].z = number as i32;
                node = self.nodes[node].next;
                for (axis, v) in [self.nodes[node].x, self.nodes[node].y].into_iter().enumerate() {
                    if v < low[axis] {
                        low[axis] = v;
                    }
                    if v > high[axis] {
                        high[axis] = v;
                    }
                }
                if node == stop {
                    break;
                }
            }
            self.blocks.push(Block { low, high, start: first, stop: node });
            if node == stop {
                return;
            }
        }
    }

    fn live(&self, mut node: usize) -> usize {
        while self.nodes[self.nodes[node].previous].next != node {
            node = self.nodes[node].next;
        }
        node
    }

    fn live_block(&mut self, number: usize) -> [usize; 2] {
        let stop = self.live(self.blocks[number].stop);
        self.blocks[number].stop = stop;
        let start = self.live(self.blocks[number].start);
        self.blocks[number].start = start;
        [start, stop]
    }

    /// Ищет вершину внешнего кольца для мостика к дыре.
    fn find_bridge(&mut self, hole: usize, outer: usize) -> Option<usize> {
        let Node { x: hx, y: hy, .. } = self.nodes[hole];
        if is_same_place(&self.nodes[hole], &self.nodes[outer]) {
            return Some(outer);
        }
        let mut nearest = f64::NEG_INFINITY;
        let mut bridge = None;
        for number in 0..self.blocks.len() {
            let Block { low, high, .. } = self.blocks[number];
            if hy < low[1] || hy > high[1] || low[0] > hx || high[0] <= nearest {
                continue;
            }
            let [mut node, stop] = self.live_block(number);
            loop {
                let next = self.nodes[node].next;
                let (a, b) = (&self.nodes[node], &self.nodes[next]);
                if is_same_place(&self.nodes[hole], b) {
                    return Some(next);
                }
                if hy <= a.y && hy >= b.y && b.y != a.y {
                    let x = a.x + ((hy - a.y) * (b.x - a.x)) / (b.y - a.y);
                    if x <= hx && x > nearest {
                        nearest = x;
                        bridge = Some(if a.x < b.x { node } else { next });
                        if x == hx {
                            return bridge;
                        }
                    }
                }
                node = next;
                if node == stop {
                    break;
                }
            }
        }
        let mut bridge = bridge?;
        let Node { x: mx, y: my, .. } = self.nodes[bridge];
        let (top, bottom) = (min(hy, my), max(hy, my));
        let (left, right) = if hy < my { (hx, nearest) } else { (nearest, hx) };
        let mut best_tan = f64::INFINITY;
        for number in 0..self.blocks.len() {
            let Block { low, high, .. } = self.blocks[number];
            if high[0] < mx || low[0] > hx || high[1] < top || low[1] > bottom {
                continue;
            }
            let [mut node, stop] = self.live_block(number);
            loop {
                let here = &self.nodes[node];
                let is_candidate = hx >= here.x && here.x >= mx && hx != here.x;
                if is_candidate && is_in_triangle([left, hy], [mx, my], [right, hy], here.x, here.y) {
                    let tan = (hy - here.y).abs() / (hx - here.x);
                    let next = self.next(node);
                    let is_visible = self.looks_inside(node, hole) || (here.y == hy && next.y == hy && next.x > hx);
                    let at = &self.nodes[bridge];
                    let is_better = tan < best_tan
                        || (tan == best_tan && (here.x > at.x || (here.x == at.x && self.does_sector_contain(bridge, node))));
                    if is_visible && is_better {
                        bridge = node;
                        best_tan = tan;
                    }
                }
                node = self.nodes[node].next;
                if node == stop {
                    break;
                }
            }
        }
        Some(bridge)
    }

    fn does_sector_contain(&self, outer: usize, inner: usize) -> bool {
        let (m, n) = (&self.nodes[outer], self.previous(inner));
        corner(self.previous(outer), m, n) < 0.0 && corner(self.next(inner), m, self.next(outer)) < 0.0
    }

    fn index_cells(&mut self, start: usize, cells: Cells) {
        let mut order = Vec::new();
        let mut node = start;
        loop {
            self.nodes[node].z = cells.cell_of(self.nodes[node].x, self.nodes[node].y);
            order.push(node);
            node = self.nodes[node].next;
            if node == start {
                break;
            }
        }
        if order.len() <= 32 {
            order.sort_by_key(|&node| self.nodes[node].z);
        } else {
            order.sort_by_key(|&node| self.nodes[node].z as u32);
        }
        for (i, &node) in order.iter().enumerate() {
            self.nodes[node].previous_z = i.checked_sub(1).map(|before| order[before]);
            self.nodes[node].next_z = order.get(i + 1).copied();
        }
    }

    fn leftmost(&self, start: usize) -> usize {
        let mut leftmost = start;
        let mut node = self.nodes[start].next;
        while node != start {
            let (here, best) = (&self.nodes[node], &self.nodes[leftmost]);
            if here.x < best.x || (here.x == best.x && here.y < best.y) {
                leftmost = node;
            }
            node = self.nodes[node].next;
        }
        leftmost
    }

    fn is_diagonal(&self, a: usize, b: usize) -> bool {
        let (at_a, at_b) = (&self.nodes[a], &self.nodes[b]);
        let (before_a, before_b) = (self.previous(a), self.previous(b));
        let is_zero_length = is_same_place(at_a, at_b) && self.corner_at(a) > 0.0 && self.corner_at(b) > 0.0;
        self.next(a).point != at_b.point
            && (is_zero_length
                || (self.looks_inside(a, b)
                    && self.looks_inside(b, a)
                    && (corner(before_a, at_a, before_b) != 0.0 || corner(at_a, before_b, at_b) != 0.0)))
            && !self.crosses_ring(a, b)
            && (is_zero_length || self.is_middle_inside(a, b))
    }

    fn crosses_ring(&self, a: usize, b: usize) -> bool {
        let (at_a, at_b) = (&self.nodes[a], &self.nodes[b]);
        let ends = [at_a.point, at_b.point];
        let (low_x, high_x) = (min(at_a.x, at_b.x), max(at_a.x, at_b.x));
        let (low_y, high_y) = (min(at_a.y, at_b.y), max(at_a.y, at_b.y));
        let mut node = a;
        loop {
            let (here, next) = (&self.nodes[node], self.next(node));
            let is_aside = (here.x > high_x && next.x > high_x)
                || (here.x < low_x && next.x < low_x)
                || (here.y > high_y && next.y > high_y)
                || (here.y < low_y && next.y < low_y);
            if !is_aside
                && !ends.contains(&here.point)
                && !ends.contains(&next.point)
                && (do_cross(here, next, at_a, at_b) || do_touch(here, next, at_a, at_b))
            {
                return true;
            }
            node = here.next;
            if node == a {
                return false;
            }
        }
    }

    /// Из вершины `a` вершина `b` видна внутрь кольца.
    fn looks_inside(&self, a: usize, b: usize) -> bool {
        let (at, to, before, after) = (&self.nodes[a], &self.nodes[b], self.previous(a), self.next(a));
        if corner(before, at, after) < 0.0 {
            corner(at, to, after) >= 0.0 && corner(at, before, to) >= 0.0
        } else {
            corner(at, to, before) < 0.0 || corner(at, after, to) < 0.0
        }
    }

    fn is_middle_inside(&self, a: usize, b: usize) -> bool {
        let (x, y) = ((self.nodes[a].x + self.nodes[b].x) / 2.0, (self.nodes[a].y + self.nodes[b].y) / 2.0);
        let mut is_inside = false;
        let mut node = a;
        loop {
            let (here, next) = (&self.nodes[node], self.next(node));
            if (here.y > y) != (next.y > y) && x < ((next.x - here.x) * (y - here.y)) / (next.y - here.y) + here.x {
                is_inside = !is_inside;
            }
            node = here.next;
            if node == a {
                return is_inside;
            }
        }
    }

    /// Делит кольцо по отрезку `a`-`b` на два или соединяет два кольца в одно. Возвращает двойника `b`.
    fn split(&mut self, a: usize, b: usize) -> usize {
        let double_a = self.nodes.len();
        let double_b = double_a + 1;
        let (after, before) = (self.nodes[a].next, self.nodes[b].previous);
        let double = |node: Node, previous, next| Node { previous, next, z: 0, previous_z: None, next_z: None, ..node };
        self.nodes.push(double(self.nodes[a], double_b, after));
        self.nodes.push(double(self.nodes[b], before, double_a));
        self.nodes[a].next = b;
        self.nodes[b].previous = a;
        self.nodes[after].previous = double_a;
        self.nodes[before].next = double_b;
        double_b
    }
}
