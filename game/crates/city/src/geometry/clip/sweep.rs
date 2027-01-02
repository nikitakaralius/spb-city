use std::cmp::Reverse;

use super::{Path, Point, round_away};
use shared::js::{max, min};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Intersection,
    Union,
    Difference,
}

/// Какие обмотки считаются внутренностью.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FillRule {
    NonZero,
    Positive,
    Negative,
}

impl FillRule {
    /// Число обмоток так, чтобы внутренность была больше нуля.
    fn depth(self, count: i32) -> i32 {
        match self {
            Self::NonZero => count.abs(),
            Self::Positive => count,
            Self::Negative => -count,
        }
    }
}

/// Многоугольник с дырами.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Polygon {
    pub outer: Path,
    pub holes: Vec<Path>,
}

/// Складывает, вычитает или пересекает контуры. Внутренность это всё, что обмотано хоть раз.
pub fn clip_paths(operation: Operation, subjects: &[Path], clips: &[Path]) -> Vec<Path> {
    run(operation, FillRule::NonZero, false, subjects, clips)
}

/// То же, но дыры разложены по своим многоугольникам.
pub fn clip_to_polygons(operation: Operation, subjects: &[Path], clips: &[Path]) -> Vec<Polygon> {
    let mut sweep = Sweep::new(operation, FillRule::NonZero, false);
    sweep.keeps_nesting = true;
    sweep.add_paths(subjects, false);
    sweep.add_paths(clips, true);
    if sweep.execute().is_some() { sweep.polygons() } else { vec![] }
}

pub(super) fn run(operation: Operation, fill: FillRule, is_reversed: bool, subjects: &[Path], clips: &[Path]) -> Vec<Path> {
    let mut sweep = Sweep::new(operation, fill, is_reversed);
    sweep.add_paths(subjects, false);
    sweep.add_paths(clips, true);
    if sweep.execute().is_some() { sweep.paths() } else { vec![] }
}

/// Наклон горизонтального ребра.
const HORIZONTAL: f64 = -9007199254740992.0;

type Link = Option<usize>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
}

/// Ребро контура. Ось y смотрит вниз: нижний конец `bottom`, верхний `top`.
#[derive(Clone, Debug)]
struct Edge {
    bottom: Point,
    current: Point,
    top: Point,
    delta: Point,
    dx: f64,
    is_clip: bool,
    side: Side,
    wind_delta: i32,
    wind_count: i32,
    /// Обмотка другими контурами.
    other_count: i32,
    /// Кусок ответа, который это ребро рисует.
    output: Link,
    next: usize,
    previous: usize,
    /// Следующее вверх ребро той же стороны.
    above: Link,
    next_active: Link,
    previous_active: Link,
    next_sorted: Link,
    previous_sorted: Link,
}

impl Edge {
    fn is_horizontal(&self) -> bool {
        self.delta.y == 0
    }

    fn x_at(&self, y: i64) -> i64 {
        if y == self.top.y { self.top.x } else { self.bottom.x + round_away(self.dx * (y - self.bottom.y) as f64) }
    }
}

struct LocalMinimum {
    y: i64,
    left: usize,
    right: usize,
}

struct Crossing {
    first: usize,
    second: usize,
    at: Point,
}

struct OutPoint {
    output: usize,
    at: Point,
    next: usize,
    previous: usize,
}

struct Output {
    /// Сам себе номер или номер куска, с которым слился.
    number: usize,
    is_hole: bool,
    first_left: Link,
    points: Link,
    bottom: Link,
}

struct Join {
    first: usize,
    second: usize,
    off: Point,
}

struct Sweep {
    operation: Operation,
    fill: FillRule,
    is_reversed: bool,
    keeps_nesting: bool,
    edges: Vec<Edge>,
    minima: Vec<LocalMinimum>,
    next_minimum: usize,
    /// Высоты, на которых что-то меняется, по возрастанию: ближайшая в конце.
    beams: Vec<i64>,
    active: Link,
    sorted: Link,
    crossings: Vec<Crossing>,
    points: Vec<OutPoint>,
    outputs: Vec<Output>,
    joins: Vec<Join>,
    ghost_joins: Vec<(usize, Point)>,
}

fn is_same_slope(a: Point, b: Point, c: Point, d: Point) -> bool {
    (a.y - b.y) * (c.x - d.x) == (a.x - b.x) * (c.y - d.y)
}

fn is_straight(a: Point, b: Point, c: Point) -> bool {
    is_same_slope(a, b, b, c)
}

fn do_overlap(a: [i64; 2], b: [i64; 2]) -> bool {
    a[0].min(a[1]) < b[0].max(b[1]) && b[0].min(b[1]) < a[0].max(a[1])
}

impl Sweep {
    fn new(operation: Operation, fill: FillRule, is_reversed: bool) -> Self {
        Self {
            operation,
            fill,
            is_reversed,
            keeps_nesting: false,
            edges: Vec::new(),
            minima: Vec::new(),
            next_minimum: 0,
            beams: Vec::new(),
            active: None,
            sorted: None,
            crossings: Vec::new(),
            points: Vec::new(),
            outputs: Vec::new(),
            joins: Vec::new(),
            ghost_joins: Vec::new(),
        }
    }

    fn add_paths(&mut self, paths: &[Path], is_clip: bool) {
        for path in paths {
            self.add_path(path, is_clip);
        }
    }

    fn add_path(&mut self, path: &[Point], is_clip: bool) {
        let mut count = path.len();
        while count > 1 && path[count - 1] == path[0] {
            count -= 1;
        }
        while count > 1 && path[count - 1] == path[count - 2] {
            count -= 1;
        }
        if count < 3 {
            return;
        }
        let base = self.edges.len();
        self.edges.extend(path[..count].iter().enumerate().map(|(i, &at)| Edge {
            bottom: Point::default(),
            current: at,
            top: Point::default(),
            delta: Point::default(),
            dx: 0.0,
            is_clip,
            side: Side::Left,
            wind_delta: 0,
            wind_count: 0,
            other_count: 0,
            output: None,
            next: base + (i + 1) % count,
            previous: base + (i + count - 1) % count,
            above: None,
            next_active: None,
            previous_active: None,
            next_sorted: None,
            previous_sorted: None,
        }));
        let Some(start) = self.drop_straight_corners(base) else { return };
        let mut is_flat = true;
        let mut e = start;
        loop {
            self.orient(e);
            e = self.edges[e].next;
            is_flat &= self.edges[e].current.y == self.edges[start].current.y;
            if e == start {
                break;
            }
        }
        if !is_flat {
            self.add_bounds(start);
        }
    }

    /// Возвращает ребро, с которого начинать, или `None`, если от контура ничего не осталось.
    fn drop_straight_corners(&mut self, mut start: usize) -> Link {
        let mut e = start;
        let mut stop = start;
        loop {
            let Edge { next, previous, current, .. } = self.edges[e];
            if next == e || previous == next {
                break;
            }
            if is_straight(self.edges[previous].current, current, self.edges[next].current) {
                if e == start {
                    start = next;
                }
                self.edges[previous].next = next;
                self.edges[next].previous = previous;
                e = previous;
                stop = e;
                continue;
            }
            e = next;
            if e == stop {
                break;
            }
        }
        (self.edges[e].previous != self.edges[e].next).then_some(start)
    }

    fn orient(&mut self, e: usize) {
        let next = self.edges[self.edges[e].next].current;
        let edge = &mut self.edges[e];
        (edge.bottom, edge.top) = if edge.current.y >= next.y { (edge.current, next) } else { (next, edge.current) };
        edge.delta = Point::new(edge.top.x - edge.bottom.x, edge.top.y - edge.bottom.y);
        edge.dx = if edge.delta.y == 0 { HORIZONTAL } else { edge.delta.x as f64 / edge.delta.y as f64 };
    }

    fn previous_of(&self, e: usize) -> &Edge {
        &self.edges[self.edges[e].previous]
    }

    /// Раскладывает рёбра контура по парам сторон, которые растут вверх из нижних точек.
    fn add_bounds(&mut self, mut e: usize) {
        if self.previous_of(e).bottom == self.previous_of(e).top {
            e = self.edges[e].next;
        }
        let mut first = None;
        loop {
            e = self.next_local_minimum(e);
            if first == Some(e) {
                break;
            }
            first = first.or(Some(e));
            let previous = self.edges[e].previous;
            let is_left_forward = self.edges[e].dx >= self.edges[previous].dx;
            let (left, right) = if is_left_forward { (e, previous) } else { (previous, e) };
            self.edges[left].side = Side::Left;
            self.edges[right].side = Side::Right;
            self.edges[left].wind_delta = if self.edges[left].next == right { -1 } else { 1 };
            self.edges[right].wind_delta = -self.edges[left].wind_delta;
            let y = self.edges[e].bottom.y;
            let after_left = self.link_bound(left, is_left_forward);
            let after_right = self.link_bound(right, !is_left_forward);
            self.insert_minimum(LocalMinimum { y, left, right });
            e = if is_left_forward { after_left } else { after_right };
        }
    }

    fn next_local_minimum(&self, mut e: usize) -> usize {
        let is_flat = |e: usize| self.edges[e].dx == HORIZONTAL;
        loop {
            while self.edges[e].bottom != self.previous_of(e).bottom || self.edges[e].current == self.edges[e].top {
                e = self.edges[e].next;
            }
            if !is_flat(e) && !is_flat(self.edges[e].previous) {
                return e;
            }
            while is_flat(self.edges[e].previous) {
                e = self.edges[e].previous;
            }
            let start = e;
            while is_flat(e) {
                e = self.edges[e].next;
            }
            if self.edges[e].top.y == self.previous_of(e).bottom.y {
                continue;
            }
            return if self.previous_of(start).bottom.x < self.edges[e].bottom.x { start } else { e };
        }
    }

    fn reverse_horizontal(&mut self, e: usize) {
        let edge = &mut self.edges[e];
        std::mem::swap(&mut edge.top.x, &mut edge.bottom.x);
    }

    /// Связывает рёбра одной стороны снизу вверх и возвращает ребро сразу за ней.
    fn link_bound(&mut self, start: usize, is_forward: bool) -> usize {
        let ahead = |sweep: &Self, e: usize| if is_forward { sweep.edges[e].next } else { sweep.edges[e].previous };
        let behind = |sweep: &Self, e: usize| if is_forward { sweep.edges[e].previous } else { sweep.edges[e].next };
        let is_flat = |sweep: &Self, e: usize| sweep.edges[e].dx == HORIZONTAL;
        if is_flat(self, start) {
            let before = &self.edges[behind(self, start)];
            let x = self.edges[start].bottom.x;
            if before.bottom.x != x && !(before.dx == HORIZONTAL && before.top.x == x) {
                self.reverse_horizontal(start);
            }
        }
        let mut last = start;
        while self.edges[last].top.y == self.edges[ahead(self, last)].bottom.y {
            last = ahead(self, last);
        }
        if is_flat(self, last) {
            let mut flat = last;
            while is_flat(self, behind(self, flat)) {
                flat = behind(self, flat);
            }
            let before = behind(self, flat);
            let (before_x, after_x) = (self.edges[before].top.x, self.edges[ahead(self, last)].top.x);
            if before_x > after_x || (!is_forward && before_x == after_x) {
                last = before;
            }
        }
        let mut e = start;
        loop {
            if e != last {
                self.edges[e].above = Some(ahead(self, e));
            }
            if is_flat(self, e) && e != start && self.edges[e].bottom.x != self.edges[behind(self, e)].top.x {
                self.reverse_horizontal(e);
            }
            if e == last {
                return ahead(self, last);
            }
            e = ahead(self, e);
        }
    }

    /// Нижние точки идут снизу вверх, новая встаёт перед равными, если она не выше первой.
    fn insert_minimum(&mut self, minimum: LocalMinimum) {
        let is_first = self.minima.first().is_none_or(|first| minimum.y >= first.y);
        let at = if is_first { 0 } else { 1 + self.minima[1..].iter().take_while(|other| minimum.y < other.y).count() };
        self.minima.insert(at, minimum);
    }

    fn insert_beam(&mut self, y: i64) {
        if let Err(at) = self.beams.binary_search(&y) {
            self.beams.insert(at, y);
        }
    }

    fn execute(&mut self) -> Option<()> {
        for number in 0..self.minima.len() {
            let LocalMinimum { y, left, right } = self.minima[number];
            self.insert_beam(y);
            for e in [left, right] {
                self.edges[e].current = self.edges[e].bottom;
            }
        }
        let bottom = self.beams.pop()?;
        self.start_bounds(bottom);
        while let Some(top) = self.beams.pop() {
            self.process_horizontals();
            self.ghost_joins.clear();
            self.process_crossings(top)?;
            self.finish_beam(top)?;
            self.start_bounds(top);
        }
        for number in 0..self.outputs.len() {
            self.fix_orientation(number);
        }
        self.join_common_edges();
        for number in 0..self.outputs.len() {
            if self.outputs[number].points.is_some() {
                self.simplify(number);
            }
        }
        Some(())
    }

    fn fix_orientation(&mut self, number: usize) {
        let Output { points: Some(points), is_hole, .. } = self.outputs[number] else { return };
        if (is_hole != self.is_reversed) == (self.area(points) > 0.0) {
            self.reverse_points(points);
        }
    }

    fn start_bounds(&mut self, y: i64) {
        while let Some(&LocalMinimum { left, right, .. }) = self.minima.get(self.next_minimum).filter(|minimum| minimum.y == y) {
            self.next_minimum += 1;
            self.insert_active(left, None);
            self.insert_active(right, Some(left));
            self.count_winding(left);
            self.edges[right].wind_count = self.edges[left].wind_count;
            self.edges[right].other_count = self.edges[left].other_count;
            let bottom = self.edges[left].bottom;
            let start = self.is_contributing(left).then(|| self.start_output(left, right, bottom));
            self.insert_beam(self.edges[left].top.y);
            if self.edges[right].is_horizontal() {
                if let Some(above) = self.edges[right].above {
                    self.insert_beam(self.edges[above].top.y);
                }
                self.push_horizontal(right);
            } else {
                self.insert_beam(self.edges[right].top.y);
            }
            if let Some(start) = start {
                self.join_new_bounds(left, right, start);
            }
            if self.edges[left].next_active != Some(right) {
                let crossing = self.edges[left].current;
                let mut e = self.edges[left].next_active;
                while let Some(between) = e.filter(|&between| between != right) {
                    self.cross(right, between, crossing);
                    e = self.edges[between].next_active;
                }
            }
        }
    }

    fn join_new_bounds(&mut self, left: usize, right: usize, start: usize) {
        if self.edges[right].is_horizontal() {
            let Edge { bottom, top, .. } = self.edges[right];
            for number in 0..self.ghost_joins.len() {
                let (point, off) = self.ghost_joins[number];
                if do_overlap([self.points[point].at.x, off.x], [bottom.x, top.x]) {
                    self.joins.push(Join { first: point, second: start, off });
                }
            }
        }
        if self.edges[left].output.is_some()
            && let Some(before) = self.edges[left].previous_active
            && self.edges[before].current.x == self.edges[left].bottom.x
        {
            self.join_with_neighbour(left, before, start);
        }
        if self.edges[left].next_active != Some(right)
            && self.edges[right].output.is_some()
            && let Some(before) = self.edges[right].previous_active
        {
            self.join_with_neighbour(right, before, start);
        }
    }

    fn join_with_neighbour(&mut self, e: usize, neighbour: usize, start: usize) {
        let (a, b) = (&self.edges[neighbour], &self.edges[e]);
        if a.output.is_some() && is_same_slope(a.current, a.top, b.current, b.top) {
            let (bottom, off) = (b.bottom, b.top);
            let second = self.add_point(neighbour, bottom);
            self.joins.push(Join { first: start, second, off });
        }
    }

    fn insert_active(&mut self, e: usize, start: Link) {
        let Some(first) = self.active else {
            self.edges[e].previous_active = None;
            self.edges[e].next_active = None;
            self.active = Some(e);
            return;
        };
        if start.is_none() && self.goes_before(e, first) {
            self.edges[e].previous_active = None;
            self.edges[e].next_active = Some(first);
            self.edges[first].previous_active = Some(e);
            self.active = Some(e);
            return;
        }
        let mut before = start.unwrap_or(first);
        while let Some(next) = self.edges[before].next_active.filter(|&next| !self.goes_before(e, next)) {
            before = next;
        }
        let next = self.edges[before].next_active;
        self.edges[e].next_active = next;
        if let Some(next) = next {
            self.edges[next].previous_active = Some(e);
        }
        self.edges[e].previous_active = Some(before);
        self.edges[before].next_active = Some(e);
    }

    fn goes_before(&self, new: usize, old: usize) -> bool {
        let (new, old) = (&self.edges[new], &self.edges[old]);
        if new.current.x != old.current.x {
            new.current.x < old.current.x
        } else if new.top.y > old.top.y {
            new.top.x < old.x_at(new.top.y)
        } else {
            old.top.x > new.x_at(old.top.y)
        }
    }

    fn is_contributing(&self, e: usize) -> bool {
        let edge = &self.edges[e];
        if self.fill.depth(edge.wind_count) != 1 {
            return false;
        }
        let is_inside_other = self.fill.depth(edge.other_count) > 0;
        match self.operation {
            Operation::Intersection => is_inside_other,
            Operation::Union => !is_inside_other,
            Operation::Difference => is_inside_other == edge.is_clip,
        }
    }

    fn count_winding(&mut self, e: usize) {
        let (is_clip, delta) = (self.edges[e].is_clip, self.edges[e].wind_delta);
        let mut before = self.edges[e].previous_active;
        while let Some(other) = before.filter(|&other| self.edges[other].is_clip != is_clip) {
            before = self.edges[other].previous_active;
        }
        let (wind_count, mut other_count, mut from) = match before {
            None => (delta, 0, self.active),
            Some(before) => {
                let before = &self.edges[before];
                let is_same_way = before.wind_delta * delta >= 0;
                let count = if before.wind_count * before.wind_delta < 0 && before.wind_count.abs() <= 1 {
                    delta
                } else if is_same_way {
                    before.wind_count + delta
                } else {
                    before.wind_count
                };
                (count, before.other_count, before.next_active)
            }
        };
        while let Some(other) = from.filter(|&other| other != e) {
            other_count += self.edges[other].wind_delta;
            from = self.edges[other].next_active;
        }
        self.edges[e].wind_count = wind_count;
        self.edges[e].other_count = other_count;
    }

    fn push_horizontal(&mut self, e: usize) {
        self.edges[e].previous_sorted = None;
        self.edges[e].next_sorted = self.sorted;
        if let Some(first) = self.sorted {
            self.edges[first].previous_sorted = Some(e);
        }
        self.sorted = Some(e);
    }

    fn pop_horizontal(&mut self) -> Link {
        let e = self.sorted?;
        self.sorted = self.edges[e].next_sorted;
        if let Some(first) = self.sorted {
            self.edges[first].previous_sorted = None;
        }
        self.edges[e].next_sorted = None;
        self.edges[e].previous_sorted = None;
        Some(e)
    }

    fn sort_active(&mut self) {
        self.sorted = self.active;
        let mut e = self.active;
        while let Some(number) = e {
            let edge = &mut self.edges[number];
            edge.previous_sorted = edge.previous_active;
            edge.next_sorted = edge.next_active;
            e = edge.next_active;
        }
    }

    fn swap_sorted(&mut self, a: usize, b: usize) {
        let links = |edge: &Edge| (edge.previous_sorted, edge.next_sorted);
        let ((a_before, a_after), (b_before, b_after)) = (links(&self.edges[a]), links(&self.edges[b]));
        if (a_before, a_after) == (None, None) || (b_before, b_after) == (None, None) {
            return;
        }
        let [(a_before, a_after), (b_before, b_after)] = swapped_links([a, b], [(a_before, a_after), (b_before, b_after)]);
        for (e, before, after) in [(a, a_before, a_after), (b, b_before, b_after)] {
            self.edges[e].previous_sorted = before;
            self.edges[e].next_sorted = after;
            if let Some(before) = before {
                self.edges[before].next_sorted = Some(e);
            }
            if let Some(after) = after {
                self.edges[after].previous_sorted = Some(e);
            }
        }
        if a_before.is_none() {
            self.sorted = Some(a);
        } else if b_before.is_none() {
            self.sorted = Some(b);
        }
    }

    fn swap_active(&mut self, a: usize, b: usize) {
        let links = |edge: &Edge| (edge.previous_active, edge.next_active);
        let (at_a, at_b) = (links(&self.edges[a]), links(&self.edges[b]));
        if at_a.0 == at_a.1 || at_b.0 == at_b.1 {
            return;
        }
        let [(a_before, a_after), (b_before, b_after)] = swapped_links([a, b], [at_a, at_b]);
        for (e, before, after) in [(a, a_before, a_after), (b, b_before, b_after)] {
            self.edges[e].previous_active = before;
            self.edges[e].next_active = after;
            if let Some(before) = before {
                self.edges[before].next_active = Some(e);
            }
            if let Some(after) = after {
                self.edges[after].previous_active = Some(e);
            }
        }
        if a_before.is_none() {
            self.active = Some(a);
        } else if b_before.is_none() {
            self.active = Some(b);
        }
    }

    fn remove_active(&mut self, e: usize) {
        let Edge { previous_active, next_active, .. } = self.edges[e];
        if previous_active.is_none() && next_active.is_none() && self.active != Some(e) {
            return;
        }
        match previous_active {
            Some(before) => self.edges[before].next_active = next_active,
            None => self.active = next_active,
        }
        if let Some(after) = next_active {
            self.edges[after].previous_active = previous_active;
        }
        self.edges[e].next_active = None;
        self.edges[e].previous_active = None;
    }

    /// Ставит на место ребра следующее над ним.
    fn climb(&mut self, e: usize, above: usize) {
        let Edge { previous_active, next_active, output, side, wind_delta, wind_count, other_count, .. } = self.edges[e];
        match previous_active {
            Some(before) => self.edges[before].next_active = Some(above),
            None => self.active = Some(above),
        }
        if let Some(after) = next_active {
            self.edges[after].previous_active = Some(above);
        }
        let edge = &mut self.edges[above];
        edge.output = output;
        edge.side = side;
        edge.wind_delta = wind_delta;
        edge.wind_count = wind_count;
        edge.other_count = other_count;
        edge.current = edge.bottom;
        edge.previous_active = previous_active;
        edge.next_active = next_active;
        if !edge.is_horizontal() {
            let y = edge.top.y;
            self.insert_beam(y);
        }
    }

    fn end_output(&mut self, a: usize, b: usize, at: Point) {
        self.add_point(a, at);
        let (Some(at_a), Some(at_b)) = (self.edges[a].output, self.edges[b].output) else { return };
        match at_a.cmp(&at_b) {
            std::cmp::Ordering::Equal => {
                self.edges[a].output = None;
                self.edges[b].output = None;
            }
            std::cmp::Ordering::Less => self.append(a, b),
            std::cmp::Ordering::Greater => self.append(b, a),
        }
    }

    fn start_output(&mut self, a: usize, b: usize, at: Point) -> usize {
        let (left, right) = if self.edges[b].is_horizontal() || self.edges[a].dx > self.edges[b].dx { (a, b) } else { (b, a) };
        let start = self.add_point(left, at);
        self.edges[right].output = self.edges[left].output;
        self.edges[left].side = Side::Left;
        self.edges[right].side = Side::Right;
        let before = self.edges[left].previous_active;
        let before = if before == Some(right) { self.edges[right].previous_active } else { before };
        if let Some(before) = before {
            let (e, other) = (&self.edges[left], &self.edges[before]);
            if other.output.is_some() && other.top.y < at.y && e.top.y < at.y {
                let (other_x, x) = (other.x_at(at.y), e.x_at(at.y));
                if other_x == x && is_same_slope(Point::new(other_x, at.y), other.top, Point::new(x, at.y), e.top) {
                    let off = e.top;
                    let second = self.add_point(before, at);
                    self.joins.push(Join { first: start, second, off });
                }
            }
        }
        start
    }

    fn add_point(&mut self, e: usize, at: Point) -> usize {
        let new = self.points.len();
        let Some(output) = self.edges[e].output else {
            let output = self.outputs.len();
            self.outputs.push(Output { number: output, is_hole: false, first_left: None, points: Some(new), bottom: None });
            self.points.push(OutPoint { output, at, next: new, previous: new });
            self.find_container(e, output);
            self.edges[e].output = Some(output);
            return new;
        };
        let first = self.first_point(output);
        let last = self.points[first].previous;
        let is_front = self.edges[e].side == Side::Left;
        let end = if is_front { first } else { last };
        if self.points[end].at == at {
            return end;
        }
        self.points.push(OutPoint { output: self.outputs[output].number, at, next: first, previous: last });
        self.points[last].next = new;
        self.points[first].previous = new;
        if is_front {
            self.outputs[output].points = Some(new);
        }
        new
    }

    /// Первая точка куска, который ещё рисуют рёбра.
    fn first_point(&self, output: usize) -> usize {
        self.outputs[output].points.expect("у куска, который рисует ребро, есть точки")
    }

    fn last_point_of(&self, e: usize, output: usize) -> usize {
        let first = self.first_point(output);
        if self.edges[e].side == Side::Left { first } else { self.points[first].previous }
    }

    fn find_container(&mut self, e: usize, output: usize) {
        let mut before = self.edges[e].previous_active;
        let mut container = None;
        while let Some(other) = before {
            if let Some(number) = self.edges[other].output {
                if container.is_none() {
                    container = Some(number);
                } else if container == Some(number) {
                    container = None;
                }
            }
            before = self.edges[other].previous_active;
        }
        self.outputs[output].first_left = container;
        self.outputs[output].is_hole = container.is_some_and(|container| !self.outputs[container].is_hole);
    }

    fn slope_between(&self, a: usize, b: usize) -> f64 {
        let (a, b) = (self.points[a].at, self.points[b].at);
        if a.y == b.y { HORIZONTAL } else { (b.x - a.x) as f64 / (b.y - a.y) as f64 }
    }

    /// Крутизна двух сторон, которые сходятся в точке.
    fn slopes_at(&self, point: usize) -> [f64; 2] {
        let at = self.points[point].at;
        let mut before = self.points[point].previous;
        while self.points[before].at == at && before != point {
            before = self.points[before].previous;
        }
        let mut after = self.points[point].next;
        while self.points[after].at == at && after != point {
            after = self.points[after].next;
        }
        [before, after].map(|other| self.slope_between(point, other).abs())
    }

    fn is_first_lower(&self, a: usize, b: usize) -> bool {
        let ([a0, a1], [b0, b1]) = (self.slopes_at(a), self.slopes_at(b));
        if max(a0, a1) == max(b0, b1) && min(a0, a1) == min(b0, b1) {
            self.area(a) > 0.0
        } else {
            (a0 >= b0 && a0 >= b1) || (a1 >= b0 && a1 >= b1)
        }
    }

    fn lowest_point(&self, start: usize) -> usize {
        let mut lowest = start;
        let mut double = None;
        let mut point = self.points[start].next;
        while point != lowest {
            let (at, low) = (self.points[point].at, self.points[lowest].at);
            if at.y > low.y || (at.y == low.y && at.x < low.x) {
                lowest = point;
                double = None;
            } else if at == low && self.points[point].next != lowest && self.points[point].previous != lowest {
                double = Some(point);
            }
            point = self.points[point].next;
        }
        if let Some(mut double) = double {
            while double != point {
                if !self.is_first_lower(point, double) {
                    lowest = double;
                }
                double = self.points[double].next;
                while self.points[double].at != self.points[lowest].at {
                    double = self.points[double].next;
                }
            }
        }
        lowest
    }

    fn bottom_of(&mut self, output: usize) -> usize {
        if let Some(bottom) = self.outputs[output].bottom {
            return bottom;
        }
        let bottom = self.lowest_point(self.first_point(output));
        self.outputs[output].bottom = Some(bottom);
        bottom
    }

    fn lowermost_output(&mut self, a: usize, b: usize) -> usize {
        let (low_a, low_b) = (self.bottom_of(a), self.bottom_of(b));
        let (at_a, at_b) = (self.points[low_a].at, self.points[low_b].at);
        let is_first = if at_a.y != at_b.y {
            at_a.y > at_b.y
        } else if at_a.x != at_b.x {
            at_a.x < at_b.x
        } else if self.points[low_a].next == low_a {
            false
        } else if self.points[low_b].next == low_b {
            true
        } else {
            self.is_first_lower(low_a, low_b)
        };
        if is_first { a } else { b }
    }

    fn is_right_of(&self, output: usize, other: usize) -> bool {
        let mut container = self.outputs[output].first_left;
        while let Some(number) = container {
            if number == other {
                return true;
            }
            container = self.outputs[number].first_left;
        }
        false
    }

    /// Какой из двух кусков знает, дыра ли это.
    fn hole_state_of(&mut self, a: usize, b: usize) -> usize {
        if self.is_right_of(a, b) {
            b
        } else if self.is_right_of(b, a) {
            a
        } else {
            self.lowermost_output(a, b)
        }
    }

    fn live_output(&self, mut output: usize) -> usize {
        while self.outputs[output].number != output {
            output = self.outputs[output].number;
        }
        output
    }

    fn connect(&mut self, a: usize, b: usize) {
        self.points[a].next = b;
        self.points[b].previous = a;
    }

    /// Приклеивает кусок, который рисует `b`, к куску `a`.
    fn append(&mut self, a: usize, b: usize) {
        let (Some(at_a), Some(at_b)) = (self.edges[a].output, self.edges[b].output) else { return };
        let hole_state = self.hole_state_of(at_a, at_b);
        let (left_a, left_b) = (self.first_point(at_a), self.first_point(at_b));
        let (right_a, right_b) = (self.points[left_a].previous, self.points[left_b].previous);
        let (side_a, side_b) = (self.edges[a].side, self.edges[b].side);
        if side_a == side_b {
            self.reverse_points(left_b);
        }
        match (side_a, side_b) {
            (Side::Left, Side::Left) | (Side::Right, Side::Right) => {
                self.connect(left_b, left_a);
                self.connect(right_a, right_b);
            }
            _ => {
                self.connect(right_b, left_a);
                self.connect(right_a, left_b);
            }
        }
        if side_a == Side::Left {
            self.outputs[at_a].points = Some(if side_b == Side::Left { right_b } else { left_b });
        }
        self.outputs[at_a].bottom = None;
        if hole_state == at_b {
            if self.outputs[at_b].first_left != Some(at_a) {
                self.outputs[at_a].first_left = self.outputs[at_b].first_left;
            }
            self.outputs[at_a].is_hole = self.outputs[at_b].is_hole;
        }
        self.outputs[at_b].points = None;
        self.outputs[at_b].bottom = None;
        self.outputs[at_b].first_left = Some(at_a);
        self.edges[a].output = None;
        self.edges[b].output = None;
        let mut e = self.active;
        while let Some(number) = e {
            if self.edges[number].output == Some(at_b) {
                self.edges[number].output = Some(at_a);
                self.edges[number].side = side_a;
                break;
            }
            e = self.edges[number].next_active;
        }
        self.outputs[at_b].number = self.outputs[at_a].number;
    }

    fn reverse_points(&mut self, start: usize) {
        let mut point = start;
        loop {
            let OutPoint { next, previous, .. } = self.points[point];
            self.points[point].next = previous;
            self.points[point].previous = next;
            point = next;
            if point == start {
                return;
            }
        }
    }

    fn trade_outputs(&mut self, a: usize, b: usize) {
        let (at_a, at_b) = (self.edges[a].output, self.edges[b].output);
        let (side_a, side_b) = (self.edges[a].side, self.edges[b].side);
        (self.edges[a].output, self.edges[a].side) = (at_b, side_b);
        (self.edges[b].output, self.edges[b].side) = (at_a, side_a);
    }

    /// Рёбра пересеклись: до точки слева было `a`, после неё слева `b`.
    fn cross(&mut self, a: usize, b: usize, at: Point) {
        let (delta_a, delta_b) = (self.edges[a].wind_delta, self.edges[b].wind_delta);
        let is_same_kind = self.edges[a].is_clip == self.edges[b].is_clip;
        if is_same_kind {
            let count = self.edges[a].wind_count;
            self.edges[a].wind_count = if count + delta_b == 0 { -count } else { count + delta_b };
            let count = self.edges[b].wind_count;
            self.edges[b].wind_count = if count - delta_a == 0 { -count } else { count - delta_a };
        } else {
            self.edges[a].other_count += delta_b;
            self.edges[b].other_count -= delta_a;
        }
        let depths = [a, b].map(|e| self.fill.depth(self.edges[e].wind_count));
        let is_edge = depths.map(|depth| depth == 0 || depth == 1);
        match (self.edges[a].output.is_some(), self.edges[b].output.is_some()) {
            (true, true) if is_edge != [true, true] || !is_same_kind => self.end_output(a, b, at),
            (true, true) => {
                self.add_point(a, at);
                self.add_point(b, at);
                self.trade_outputs(a, b);
            }
            (true, false) if is_edge[1] => {
                self.add_point(a, at);
                self.trade_outputs(a, b);
            }
            (false, true) if is_edge[0] => {
                self.add_point(b, at);
                self.trade_outputs(a, b);
            }
            (false, false) if is_edge == [true, true] => {
                let is_start = !is_same_kind || (depths == [1, 1] && self.starts_output_at(a, b));
                if is_start {
                    self.start_output(a, b, at);
                } else if depths != [1, 1] {
                    let sides = (self.edges[a].side, self.edges[b].side);
                    (self.edges[b].side, self.edges[a].side) = sides;
                }
            }
            _ => {}
        }
    }

    fn starts_output_at(&self, a: usize, b: usize) -> bool {
        let depths = [a, b].map(|e| self.fill.depth(self.edges[e].other_count));
        let (are_inside, are_outside) = (depths.iter().all(|&depth| depth > 0), depths.iter().all(|&depth| depth <= 0));
        match self.operation {
            Operation::Intersection => are_inside,
            Operation::Union => are_outside,
            Operation::Difference if self.edges[a].is_clip => are_inside,
            Operation::Difference => are_outside,
        }
    }

    fn process_horizontals(&mut self) {
        while let Some(e) = self.pop_horizontal() {
            self.process_horizontal(e);
        }
    }

    fn direction_of(&self, e: usize) -> Direction {
        if self.edges[e].bottom.x < self.edges[e].top.x { Direction::Right } else { Direction::Left }
    }

    fn neighbour(&self, e: usize, direction: Direction) -> Link {
        if direction == Direction::Right { self.edges[e].next_active } else { self.edges[e].previous_active }
    }

    fn horizontal_above(&self, e: usize) -> Link {
        self.edges[e].above.filter(|&above| self.edges[above].is_horizontal())
    }

    /// Запоминает стыки с другими горизонтальными рёбрами на той же высоте.
    fn join_horizontals(&mut self, e: usize, point: usize) {
        let span = [self.edges[e].bottom.x, self.edges[e].top.x];
        let mut other = self.sorted;
        while let Some(number) = other {
            if let Some(output) = self.edges[number].output
                && do_overlap(span, [self.edges[number].bottom.x, self.edges[number].top.x])
            {
                let first = self.last_point_of(number, output);
                self.joins.push(Join { first, second: point, off: self.edges[number].top });
            }
            other = self.edges[number].next_sorted;
        }
    }

    fn process_horizontal(&mut self, mut e: usize) {
        let mut direction = self.direction_of(e);
        let mut last = e;
        while let Some(above) = self.horizontal_above(last) {
            last = above;
        }
        let pair = if self.edges[last].above.is_none() { self.maxima_pair(last) } else { None };
        let mut point = None;
        loop {
            let mut other = self.neighbour(e, direction);
            while let Some(crossed) = other {
                let x = self.edges[crossed].current.x;
                let (top, bottom) = (self.edges[e].top, self.edges[e].bottom);
                let is_past = if direction == Direction::Right { x > top.x } else { x < top.x };
                let is_end = x == top.x && self.edges[e].above.is_some_and(|above| self.edges[crossed].dx < self.edges[above].dx);
                if is_past || is_end {
                    break;
                }
                if self.edges[e].output.is_some() {
                    let new = self.add_point(e, self.edges[crossed].current);
                    point = Some(new);
                    self.join_horizontals(e, new);
                    self.ghost_joins.push((new, bottom));
                }
                if Some(crossed) == pair && e == last {
                    if self.edges[e].output.is_some() {
                        self.end_output(e, crossed, top);
                    }
                    self.remove_active(e);
                    self.remove_active(crossed);
                    return;
                }
                let at = Point::new(x, self.edges[e].current.y);
                if direction == Direction::Right {
                    self.cross(e, crossed, at)
                } else {
                    self.cross(crossed, e, at)
                }
                other = self.neighbour(crossed, direction);
                self.swap_active(e, crossed);
            }
            let Some(above) = self.horizontal_above(e) else { break };
            self.climb(e, above);
            e = above;
            if self.edges[e].output.is_some() {
                self.add_point(e, self.edges[e].bottom);
            }
            direction = self.direction_of(e);
        }
        if let (Some(output), None) = (self.edges[e].output, point) {
            let end = self.last_point_of(e, output);
            self.join_horizontals(e, end);
            self.ghost_joins.push((end, self.edges[e].top));
        }
        let is_drawn = self.edges[e].output.is_some();
        let end = is_drawn.then(|| self.add_point(e, self.edges[e].top));
        let Some(above) = self.edges[e].above else {
            self.remove_active(e);
            return;
        };
        self.climb(e, above);
        if let (Some(first), Some(next)) = (end, self.edges[above].next_active) {
            let (e, next_edge) = (&self.edges[above], &self.edges[next]);
            let is_parallel = e.delta.y * next_edge.delta.x == e.delta.x * next_edge.delta.y;
            let is_touching = next_edge.current == e.bottom && next_edge.output.is_some() && next_edge.current.y > next_edge.top.y;
            if is_touching && is_parallel {
                let (bottom, off) = (e.bottom, e.top);
                let second = self.add_point(next, bottom);
                self.joins.push(Join { first, second, off });
            }
        }
    }

    fn maxima_pair(&self, e: usize) -> Link {
        let Edge { next, previous, top, .. } = self.edges[e];
        [next, previous].into_iter().find(|&other| self.edges[other].top == top && self.edges[other].above.is_none())
    }

    /// Пара, которая ещё в работе.
    fn active_maxima_pair(&self, e: usize) -> Link {
        let is_active = |pair: &usize| {
            let pair = &self.edges[*pair];
            pair.next_active != pair.previous_active || pair.is_horizontal()
        };
        self.maxima_pair(e).filter(is_active)
    }

    fn process_crossings(&mut self, y: i64) -> Option<()> {
        if self.active.is_none() {
            return Some(());
        }
        self.find_crossings(y);
        if self.crossings.len() > 1 {
            self.order_crossings()?;
        }
        for Crossing { first, second, at } in std::mem::take(&mut self.crossings) {
            self.cross(first, second, at);
            self.swap_active(first, second);
        }
        self.sorted = None;
        Some(())
    }

    fn find_crossings(&mut self, y: i64) {
        self.sort_active();
        let mut e = self.active;
        while let Some(number) = e {
            self.edges[number].current.x = self.edges[number].x_at(y);
            e = self.edges[number].next_active;
        }
        let mut is_changed = true;
        while is_changed && let Some(first) = self.sorted {
            is_changed = false;
            let mut e = first;
            while let Some(next) = self.edges[e].next_sorted {
                if self.edges[e].current.x > self.edges[next].current.x {
                    let mut at = self.crossing_point(e, next);
                    if at.y < y {
                        at = Point::new(self.edges[e].x_at(y), y);
                    }
                    self.crossings.push(Crossing { first: e, second: next, at });
                    self.swap_sorted(e, next);
                    is_changed = true;
                } else {
                    e = next;
                }
            }
            let Some(before) = self.edges[e].previous_sorted else { break };
            self.edges[before].next_sorted = None;
        }
        self.sorted = None;
    }

    fn order_crossings(&mut self) -> Option<()> {
        self.crossings.sort_by_key(|crossing| Reverse(crossing.at.y));
        self.sort_active();
        for i in 0..self.crossings.len() {
            let is_adjacent = |crossing: &Crossing| {
                let first = &self.edges[crossing.first];
                first.next_sorted == Some(crossing.second) || first.previous_sorted == Some(crossing.second)
            };
            let j = i + self.crossings[i..].iter().position(is_adjacent)?;
            self.crossings.swap(i, j);
            self.swap_sorted(self.crossings[i].first, self.crossings[i].second);
        }
        Some(())
    }

    fn crossing_point(&self, a: usize, b: usize) -> Point {
        let (a, b) = (&self.edges[a], &self.edges[b]);
        if a.dx == b.dx {
            return Point::new(a.x_at(a.current.y), a.current.y);
        }
        let y_on = |edge: &Edge, x: i64| {
            if edge.is_horizontal() {
                edge.bottom.y
            } else {
                let base = edge.bottom.y as f64 - edge.bottom.x as f64 / edge.dx;
                round_away(x as f64 / edge.dx + base)
            }
        };
        let steeper = |a: &Edge, b: &Edge, y: i64| if a.dx.abs() < b.dx.abs() { a.x_at(y) } else { b.x_at(y) };
        let mut at;
        if a.delta.x == 0 {
            at = Point::new(a.bottom.x, y_on(b, a.bottom.x));
        } else if b.delta.x == 0 {
            at = Point::new(b.bottom.x, y_on(a, b.bottom.x));
        } else {
            let base_a = a.bottom.x as f64 - a.bottom.y as f64 * a.dx;
            let base_b = b.bottom.x as f64 - b.bottom.y as f64 * b.dx;
            let q = (base_b - base_a) / (a.dx - b.dx);
            let x = if a.dx.abs() < b.dx.abs() { a.dx * q + base_a } else { b.dx * q + base_b };
            at = Point::new(round_away(x), round_away(q));
        }
        if at.y < a.top.y || at.y < b.top.y {
            if a.top.y > b.top.y {
                return Point::new(b.x_at(a.top.y), a.top.y);
            }
            at = Point::new(steeper(a, b, b.top.y), b.top.y);
        }
        if at.y > a.current.y {
            at.y = a.current.y;
            at.x = if a.dx.abs() > b.dx.abs() { b.x_at(at.y) } else { a.x_at(at.y) };
        }
        at
    }

    /// Рёбра дошли до высоты `y`: закрывает вершины и ставит следующие рёбра.
    fn finish_beam(&mut self, y: i64) -> Option<()> {
        let mut e = self.active;
        while let Some(number) = e {
            let is_top = self.edges[number].top.y == y;
            let above = self.edges[number].above;
            let ends_here =
                is_top && above.is_none() && self.active_maxima_pair(number).is_none_or(|pair| !self.edges[pair].is_horizontal());
            if ends_here {
                let before = self.edges[number].previous_active;
                self.finish_maximum(number)?;
                e = match before {
                    Some(before) => self.edges[before].next_active,
                    None => self.active,
                };
                continue;
            }
            let mut current = number;
            if is_top && let Some(above) = self.horizontal_above(number) {
                self.climb(number, above);
                current = above;
                if self.edges[above].output.is_some() {
                    self.add_point(above, self.edges[above].bottom);
                }
                self.push_horizontal(above);
            } else {
                self.edges[number].current = Point::new(self.edges[number].x_at(y), y);
            }
            e = self.edges[current].next_active;
        }
        self.process_horizontals();
        let mut e = self.active;
        while let Some(number) = e {
            let mut current = number;
            if self.edges[number].top.y == y
                && let Some(above) = self.edges[number].above
            {
                let point = self.edges[number].output.is_some().then(|| self.add_point(number, self.edges[number].top));
                self.climb(number, above);
                current = above;
                if let Some(point) = point {
                    self.join_climbed(above, point);
                }
            }
            e = self.edges[current].next_active;
        }
        Some(())
    }

    fn join_climbed(&mut self, e: usize, point: usize) {
        let edge = &self.edges[e];
        let touches = |other: &usize| {
            let other = &self.edges[*other];
            other.current == edge.bottom
                && other.output.is_some()
                && other.current.y == other.top.y
                && is_same_slope(edge.current, edge.top, other.current, other.top)
        };
        let neighbour = edge.previous_active.filter(touches).or_else(|| edge.next_active.filter(touches));
        if let Some(neighbour) = neighbour {
            let (bottom, off) = (edge.bottom, edge.top);
            let second = self.add_point(neighbour, bottom);
            self.joins.push(Join { first: point, second, off });
        }
    }

    /// `None`: рёбра разошлись с ответом, считать дальше нечего.
    fn finish_maximum(&mut self, e: usize) -> Option<()> {
        let top = self.edges[e].top;
        let Some(pair) = self.active_maxima_pair(e) else {
            if self.edges[e].output.is_some() {
                self.add_point(e, top);
            }
            self.remove_active(e);
            return Some(());
        };
        while let Some(next) = self.edges[e].next_active.filter(|&next| next != pair) {
            self.cross(e, next, top);
            self.swap_active(e, next);
        }
        match (self.edges[e].output, self.edges[pair].output) {
            (None, None) => {}
            (Some(_), Some(_)) => self.end_output(e, pair, top),
            _ => return None,
        }
        self.remove_active(e);
        self.remove_active(pair);
        Some(())
    }

    /// Убирает повторы точек и лишние точки на прямых.
    fn simplify(&mut self, output: usize) {
        self.outputs[output].bottom = None;
        let Some(mut point) = self.outputs[output].points else { return };
        let mut last_good = None;
        loop {
            let OutPoint { at, next, previous, .. } = self.points[point];
            if previous == point || previous == next {
                self.outputs[output].points = None;
                return;
            }
            let (before, after) = (self.points[previous].at, self.points[next].at);
            if at == after || at == before || is_straight(before, at, after) {
                last_good = None;
                self.connect(previous, next);
                point = previous;
            } else if last_good == Some(point) {
                break;
            } else {
                last_good = last_good.or(Some(point));
                point = next;
            }
        }
        self.outputs[output].points = Some(point);
    }

    fn area(&self, start: usize) -> f64 {
        let mut area = 0.0;
        let mut point = start;
        loop {
            let at = self.points[point].at;
            let before = self.points[self.points[point].previous].at;
            area += (before.x + at.x) as f64 * (before.y - at.y) as f64;
            point = self.points[point].next;
            if point == start {
                return area * 0.5;
            }
        }
    }

    fn double_point(&mut self, point: usize, is_after: bool) -> usize {
        let new = self.points.len();
        let OutPoint { output, at, next, previous } = self.points[point];
        let (before, after) = if is_after { (point, next) } else { (previous, point) };
        self.points.push(OutPoint { output, at, next: after, previous: before });
        self.points[before].next = new;
        self.points[after].previous = new;
        new
    }

    /// Сдвигает конец горизонтального стыка в точку `at` и удваивает его.
    fn split_horizontal(&mut self, mut point: usize, direction: Direction, at: Point, discards_left: bool) -> [usize; 2] {
        let is_rightward = direction == Direction::Right;
        loop {
            let next = self.points[point].next;
            let (here, there) = (self.points[point].at, self.points[next].at);
            let is_between = if is_rightward { there.x <= at.x && there.x >= here.x } else { there.x >= at.x && there.x <= here.x };
            if !is_between || there.y != at.y {
                break;
            }
            point = next;
        }
        if discards_left == is_rightward && self.points[point].at.x != at.x {
            point = self.points[point].next;
        }
        let is_after = discards_left != is_rightward;
        let mut double = self.double_point(point, is_after);
        if self.points[double].at != at {
            point = double;
            self.points[point].at = at;
            double = self.double_point(point, is_after);
        }
        [point, double]
    }

    fn join_horizontal(&mut self, a: [usize; 2], b: [usize; 2], at: Point, discards_left: bool) -> bool {
        let direction = |[from, to]: [usize; 2]| {
            if self.points[from].at.x > self.points[to].at.x { Direction::Left } else { Direction::Right }
        };
        let (to_a, to_b) = (direction(a), direction(b));
        if to_a == to_b {
            return false;
        }
        let [a, double_a] = self.split_horizontal(a[0], to_a, at, discards_left);
        let [b, double_b] = self.split_horizontal(b[0], to_b, at, discards_left);
        if (to_a == Direction::Right) == discards_left {
            self.connect(b, a);
            self.connect(double_a, double_b);
        } else {
            self.connect(a, b);
            self.connect(double_b, double_a);
        }
        true
    }

    /// Соединяет два места ответа. Возвращает по точке от каждого получившегося куска.
    fn join_points(&mut self, join: &Join, is_same_output: bool) -> Option<[usize; 2]> {
        let (a, b, off) = (join.first, join.second, join.off);
        let (at_a, at_b) = (self.points[a].at, self.points[b].at);
        if at_a.y == off.y {
            if off == at_a && off == at_b {
                return if is_same_output { self.join_touching(a, b, off) } else { None };
            }
            return self.join_flat(a, b);
        }
        let (double_a, is_reversed_a) = self.side_towards(a, off)?;
        let (double_b, is_reversed_b) = self.side_towards(b, off)?;
        if double_a == a || double_b == b || double_a == double_b || (is_same_output && is_reversed_a == is_reversed_b) {
            return None;
        }
        Some(self.weld(a, b, is_reversed_a))
    }

    fn weld(&mut self, a: usize, b: usize, is_reversed: bool) -> [usize; 2] {
        let double_a = self.double_point(a, !is_reversed);
        let double_b = self.double_point(b, is_reversed);
        if is_reversed {
            self.connect(b, a);
            self.connect(double_a, double_b);
        } else {
            self.connect(a, b);
            self.connect(double_b, double_a);
        }
        [a, double_a]
    }

    fn join_touching(&mut self, a: usize, b: usize, off: Point) -> Option<[usize; 2]> {
        let is_reversed = |start: usize| {
            let mut point = self.points[start].next;
            while point != start && self.points[point].at == off {
                point = self.points[point].next;
            }
            self.points[point].at.y > off.y
        };
        let is_reversed_a = is_reversed(a);
        (is_reversed_a != is_reversed(b)).then(|| self.weld(a, b, is_reversed_a))
    }

    fn join_flat(&mut self, mut a: usize, mut b: usize) -> Option<[usize; 2]> {
        let is_level = |sweep: &Self, from: usize, to: usize| sweep.points[from].at.y == sweep.points[to].at.y;
        let mut end_a = a;
        while let previous = self.points[a].previous
            && is_level(self, previous, a)
            && previous != end_a
            && previous != b
        {
            a = previous;
        }
        while let next = self.points[end_a].next
            && is_level(self, next, end_a)
            && next != a
            && next != b
        {
            end_a = next;
        }
        if [a, b].contains(&self.points[end_a].next) {
            return None;
        }
        let mut end_b = b;
        while let previous = self.points[b].previous
            && is_level(self, previous, b)
            && previous != end_b
            && previous != end_a
        {
            b = previous;
        }
        while let next = self.points[end_b].next
            && is_level(self, next, end_b)
            && next != b
            && next != a
        {
            end_b = next;
        }
        if [a, b].contains(&self.points[end_b].next) {
            return None;
        }
        let [x_a, x_end_a, x_b, x_end_b] = [a, end_a, b, end_b].map(|point| self.points[point].at.x);
        let left = x_a.min(x_end_a).max(x_b.min(x_end_b));
        let right = x_a.max(x_end_a).min(x_b.max(x_end_b));
        if left >= right {
            return None;
        }
        let shared = left..=right;
        let (at, discards_left) = if shared.contains(&x_a) {
            (a, x_a > x_end_a)
        } else if shared.contains(&x_b) {
            (b, x_b > x_end_b)
        } else if shared.contains(&x_end_a) {
            (end_a, x_end_a > x_a)
        } else {
            (end_b, x_end_b > x_b)
        };
        let at = self.points[at].at;
        self.join_horizontal([a, end_a], [b, end_b], at, discards_left).then_some([a, b])
    }

    /// Ближайшая точка в сторону `off` и правда ли, что идти к ней назад.
    fn side_towards(&self, start: usize, off: Point) -> Option<(usize, bool)> {
        let at = self.points[start].at;
        let is_wrong = |point: usize| {
            let there = self.points[point].at;
            there.y > at.y || !is_straight(at, there, off)
        };
        let mut point = self.points[start].next;
        while self.points[point].at == at && point != start {
            point = self.points[point].next;
        }
        if !is_wrong(point) {
            return Some((point, false));
        }
        point = self.points[start].previous;
        while self.points[point].at == at && point != start {
            point = self.points[point].previous;
        }
        (!is_wrong(point)).then_some((point, true))
    }

    /// `None`, если точка на границе.
    fn is_point_inside(&self, at: Point, polygon: usize) -> Option<bool> {
        let mut is_inside = false;
        let mut point = polygon;
        loop {
            let a = self.points[point].at;
            point = self.points[point].next;
            let b = self.points[point].at;
            if b.y == at.y && (b.x == at.x || (a.y == at.y && (b.x > at.x) == (a.x < at.x))) {
                return None;
            }
            if (a.y < at.y) != (b.y < at.y) {
                if a.x >= at.x && b.x > at.x {
                    is_inside = !is_inside;
                } else if a.x >= at.x || b.x > at.x {
                    let d = (a.x - at.x) * (b.y - at.y) - (b.x - at.x) * (a.y - at.y);
                    if d == 0 {
                        return None;
                    }
                    if (d > 0) == (b.y > a.y) {
                        is_inside = !is_inside;
                    }
                }
            }
            if point == polygon {
                return Some(is_inside);
            }
        }
    }

    fn is_polygon_inside(&self, inner: usize, outer: usize) -> bool {
        let mut point = inner;
        loop {
            if let Some(is_inside) = self.is_point_inside(self.points[point].at, outer) {
                return is_inside;
            }
            point = self.points[point].next;
            if point == inner {
                return true;
            }
        }
    }

    fn live_container(&self, mut container: Link) -> Link {
        while let Some(number) = container.filter(|&number| self.outputs[number].points.is_none()) {
            container = self.outputs[number].first_left;
        }
        container
    }

    /// Кусок разделился на два рядом: вложенные в старый могли оказаться в новом.
    fn move_nested(&mut self, from: usize, to: usize) {
        let Some(outer) = self.outputs[to].points else { return };
        for number in 0..self.outputs.len() {
            if let Some(points) = self.outputs[number].points
                && self.live_container(self.outputs[number].first_left) == Some(from)
                && self.is_polygon_inside(points, outer)
            {
                self.outputs[number].first_left = Some(to);
            }
        }
    }

    /// Кусок разделился на внешний и внутренний: ищет заново, кто в ком лежит.
    fn renest(&mut self, inner: usize, outer: usize) {
        let container = self.outputs[outer].first_left;
        let (Some(inner_points), Some(outer_points)) = (self.outputs[inner].points, self.outputs[outer].points) else { return };
        for number in (0..self.outputs.len()).filter(|&number| number != inner && number != outer) {
            let Some(points) = self.outputs[number].points else { continue };
            let first_left = self.outputs[number].first_left;
            let live = self.live_container(first_left);
            if live != container && live != Some(inner) && live != Some(outer) {
                continue;
            }
            if self.is_polygon_inside(points, inner_points) {
                self.outputs[number].first_left = Some(inner);
            } else if self.is_polygon_inside(points, outer_points) {
                self.outputs[number].first_left = Some(outer);
            } else if first_left == Some(inner) || first_left == Some(outer) {
                self.outputs[number].first_left = container;
            }
        }
    }

    fn join_common_edges(&mut self) {
        for join in std::mem::take(&mut self.joins) {
            let a = self.live_output(self.points[join.first].output);
            let b = self.live_output(self.points[join.second].output);
            if self.outputs[a].points.is_none() || self.outputs[b].points.is_none() {
                continue;
            }
            let hole_state = if a == b { a } else { self.hole_state_of(a, b) };
            let Some([first, second]) = self.join_points(&join, a == b) else { continue };
            if a == b {
                self.split_output(a, first, second);
                continue;
            }
            self.outputs[b].points = None;
            self.outputs[b].bottom = None;
            self.outputs[b].number = self.outputs[a].number;
            self.outputs[a].is_hole = self.outputs[hole_state].is_hole;
            if hole_state == b {
                self.outputs[a].first_left = self.outputs[b].first_left;
            }
            self.outputs[b].first_left = Some(a);
            if self.keeps_nesting {
                for number in 0..self.outputs.len() {
                    let is_inside = self.live_container(self.outputs[number].first_left) == Some(b);
                    if self.outputs[number].points.is_some() && is_inside {
                        self.outputs[number].first_left = Some(a);
                    }
                }
            }
        }
    }

    /// Стык поделил кусок на два.
    fn split_output(&mut self, a: usize, first: usize, second: usize) {
        self.outputs[a].points = Some(first);
        self.outputs[a].bottom = None;
        let new = self.outputs.len();
        self.outputs.push(Output { number: new, is_hole: false, first_left: None, points: Some(second), bottom: None });
        let mut point = second;
        loop {
            self.points[point].output = new;
            point = self.points[point].previous;
            if point == second {
                break;
            }
        }
        if self.is_polygon_inside(second, first) {
            self.outputs[new].is_hole = !self.outputs[a].is_hole;
            self.outputs[new].first_left = Some(a);
            if self.keeps_nesting {
                self.renest(new, a);
            }
            self.fix_orientation(new);
        } else if self.is_polygon_inside(first, second) {
            self.outputs[new].is_hole = self.outputs[a].is_hole;
            self.outputs[a].is_hole = !self.outputs[new].is_hole;
            self.outputs[new].first_left = self.outputs[a].first_left;
            self.outputs[a].first_left = Some(new);
            if self.keeps_nesting {
                self.renest(a, new);
            }
            self.fix_orientation(a);
        } else {
            self.outputs[new].is_hole = self.outputs[a].is_hole;
            self.outputs[new].first_left = self.outputs[a].first_left;
            if self.keeps_nesting {
                self.move_nested(a, new);
            }
        }
    }

    fn path_of(&self, output: usize) -> Path {
        let Some(first) = self.outputs[output].points else { return vec![] };
        let start = self.points[first].previous;
        let mut path = vec![self.points[start].at];
        let mut point = self.points[start].previous;
        while point != start {
            path.push(self.points[point].at);
            point = self.points[point].previous;
        }
        path
    }

    fn paths(&self) -> Vec<Path> {
        (0..self.outputs.len()).map(|output| self.path_of(output)).filter(|path| path.len() > 1).collect()
    }

    fn polygons(&mut self) -> Vec<Polygon> {
        let mut paths: Vec<Path> = (0..self.outputs.len()).map(|output| self.path_of(output)).collect();
        for output in (0..paths.len()).filter(|&output| paths[output].len() > 2) {
            let Output { is_hole, mut first_left, .. } = self.outputs[output];
            while let Some(container) =
                first_left.filter(|&number| self.outputs[number].is_hole == is_hole || self.outputs[number].points.is_none())
            {
                first_left = self.outputs[container].first_left;
            }
            self.outputs[output].first_left = first_left;
        }
        let mut nested = vec![Vec::new(); paths.len()];
        let mut roots = Vec::new();
        for output in (0..paths.len()).filter(|&output| paths[output].len() > 2) {
            match self.outputs[output].first_left.filter(|&container| paths[container].len() > 2) {
                Some(container) => nested[container].push(output),
                None => roots.push(output),
            }
        }
        let mut polygons = Vec::new();
        for root in roots {
            collect_polygons(root, &nested, &mut paths, &mut polygons);
        }
        polygons
    }
}

/// Острова внутри дыр идут раньше самого многоугольника.
fn collect_polygons(outer: usize, nested: &[Vec<usize>], paths: &mut [Path], polygons: &mut Vec<Polygon>) {
    let mut polygon = Polygon { outer: std::mem::take(&mut paths[outer]), holes: Vec::new() };
    for &hole in &nested[outer] {
        polygon.holes.push(std::mem::take(&mut paths[hole]));
        for &island in &nested[hole] {
            collect_polygons(island, nested, paths, polygons);
        }
    }
    polygons.push(polygon);
}

/// Соседи двух звеньев списка после их обмена: пара «до» и «после» для каждого.
fn swapped_links([a, b]: [usize; 2], [at_a, at_b]: [(Link, Link); 2]) -> [(Link, Link); 2] {
    if at_a.1 == Some(b) {
        [(Some(b), at_b.1), (at_a.0, Some(a))]
    } else if at_b.1 == Some(a) {
        [(at_b.0, Some(b)), (Some(a), at_a.1)]
    } else {
        [at_b, at_a]
    }
}
