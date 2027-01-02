use crate::meshes::{MeshKey, Meshes};
use gpu::scene::Store;

/// Деление тяжёлой карты на части: за кадр рисуют столько треугольников, сколько в бюджете.
#[derive(Clone, Debug)]
pub struct ShadowSplit {
    id: u32,
    budget: f64,
    /// во сколько треугольников считать сам вызов рисования
    call_cost: f64,
    pub(super) parts_done: u32,
    pub(super) part_count: u32,
}

/// Сколько треугольников в сетке с её экземплярами.
fn count_triangles(store: &Store, meshes: &Meshes, key: MeshKey) -> f64 {
    let Some(geometry) = store[meshes[key].node].geometry().map(|geometry| &store[geometry]) else { return 0. };
    let whole = geometry.index().map_or_else(|| geometry.get("position").map_or(0, |position| position.count()), |index| index.rows());
    let instances = geometry.instances.map_or(1., |count| (count as f64).min(1e9));
    whole.min(geometry.draw_range.count) as f64 / 3. * instances
}

impl ShadowSplit {
    pub(super) fn new(id: u32, budget: f64, call_cost: f64) -> Self {
        Self { id, budget, call_cost, parts_done: 0, part_count: 1 }
    }

    /// Бюджет могут поменять между частями.
    pub(super) fn set_budget(&mut self, budget: f64) {
        self.budget = budget;
    }

    pub(super) fn is_done(&self) -> bool {
        self.parts_done >= self.part_count
    }

    /// Сколько частей готово и сколько всего.
    pub fn progress(&self) -> (u32, u32) {
        (self.parts_done, self.part_count)
    }

    /// Раскладывает предметы по частям: cost и set для каждого по порядку. Зовётся на первой части.
    pub(crate) fn deal(&mut self, count: usize, cost: impl Fn(usize) -> f64, mut set: impl FnMut(usize, (u32, u32))) {
        if self.parts_done > 0 {
            return;
        }
        let mut total = 0.;
        for at in 0..count {
            set(at, (self.id, (total / self.budget) as u32));
            total += cost(at) + self.call_cost;
        }
        self.part_count = ((total / self.budget).ceil() as u32).max(1);
    }

    /// Рисовать ли предмет в этой части. Появившиеся по ходу дела попадают в последнюю.
    pub(crate) fn takes(&self, (id, part): (u32, u32)) -> bool {
        let last = self.part_count - 1;
        (if id == self.id { part.min(last) } else { last }) == self.parts_done
    }

    /// Оставляет в списке только предметы этой части.
    pub(crate) fn cut(&mut self, store: &Store, meshes: &mut Meshes, drawn: &mut Vec<MeshKey>) {
        let costs: Vec<f64> =
            if self.parts_done > 0 { vec![] } else { drawn.iter().map(|&key| count_triangles(store, meshes, key)).collect() };
        self.deal(drawn.len(), |at| costs[at], |at, part| meshes[drawn[at]].shadow_part = part);
        drawn.retain(|&key| self.takes(meshes[key].shadow_part));
    }
}
