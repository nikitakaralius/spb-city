//! Череп и очки внизу экрана, когда игрок кого-то убил.

use shared::js;

use crate::shots::Hit;

const SHOWN: f64 = 2600.0;
const MOST: usize = 6;
const HEAD: f64 = 0.3;
const WORTH_TELLING: f64 = 50.0;
const FAR: f64 = 100.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kill {
    pub name: String,
    pub is_officer: bool,
    /// Чем закончился последний выстрел по этому человеку.
    pub is_head: bool,
    pub distance: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reward {
    pub points: u32,
    pub details: String,
}

pub fn is_head(hit: &Hit) -> bool {
    hit.target.is_some_and(|target| hit.point.y > target.bottom + target.height - HEAD)
}

/// Очки за убийство и чем оно особенное.
pub fn reward_of(kill: &Kill) -> Reward {
    let points = if kill.is_officer { 50 } else { 100 } + if kill.is_head { 25 } else { 0 } + if kill.distance >= FAR { 25 } else { 0 };
    let head = kill.is_head.then(|| "В голову".to_owned());
    let far = (kill.distance >= WORTH_TELLING).then(|| format!("{} м", js::to_text(js::round(kill.distance))));
    Reward { points, details: [head, far].into_iter().flatten().collect::<Vec<_>>().join(" · ") }
}

/// Что показывает метка. Убийства подряд встают в ряд, очки складываются.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KillMark {
    /// Черепа слева направо. `true`: в голову, он жёлтый.
    pub skulls: Vec<bool>,
    pub points: u32,
    pub name: String,
    pub details: String,
    /// Когда метка погаснет, мс.
    until: f64,
    /// Когда убили последнего: с этого времени черепа и очки подпрыгивают.
    pub since: f64,
}

impl KillMark {
    /// `now`: миллисекунды. Звук `kill` играет тот, кто зовёт.
    pub fn show(&mut self, kill: &Kill, now: f64) {
        if !self.is_shown(now) {
            self.points = 0;
            self.skulls.clear();
        }
        let reward = reward_of(kill);
        self.points += reward.points;
        self.skulls.push(kill.is_head);
        let extra = self.skulls.len().saturating_sub(MOST);
        self.skulls.drain(..extra);
        self.name.clone_from(&kill.name);
        self.details = reward.details;
        self.since = now;
        self.until = now + SHOWN;
    }

    pub fn is_shown(&self, now: f64) -> bool {
        now < self.until
    }
}
