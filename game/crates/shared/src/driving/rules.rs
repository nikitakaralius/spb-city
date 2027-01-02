//! Правила движения по дорогам: направления, полосы, повороты, запреты. Данные лежат в `routes.json`.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::city::{BadPack, Road};
use crate::js;

/// Осевая линия.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CenterLine {
    Approach,
    Double,
    Contraflow,
    NoPassing,
}

/// Общий разделитель с соседней дорогой: где он идёт по своей дороге, где по соседней и насколько сдвинут.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct LaneSeam {
    pub peer: usize,
    pub from: f64,
    pub to: f64,
    pub peer_from: f64,
    pub peer_to: f64,
    pub low: f64,
    pub high: f64,
    pub is_double: bool,
}

/// Разделители полос на дороге.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaneLines {
    /// Запреты перестроения по попутным полосам.
    #[serde(rename = "f")]
    pub forward: Option<Vec<u8>>,
    /// То же по встречным.
    #[serde(rename = "b")]
    pub backward: Option<Vec<u8>>,
    pub center: Option<CenterLine>,
    /// Разметки на дороге нет.
    #[serde(rename = "unmarked")]
    pub is_unmarked: bool,
    #[serde(rename = "approach")]
    pub is_approach: bool,
    /// Пропуск разметки у узла, метры.
    pub gaps: BTreeMap<u64, f64>,
    #[serde(rename = "innerEdge")]
    pub has_inner_edge: bool,
    #[serde(rename = "partialPair")]
    pub is_partial_pair: bool,
    pub seams: Vec<LaneSeam>,
    pub inset: Option<f64>,
}

/// Запрет или предписание поворота: с какого направления и на какую дорогу.
#[derive(Clone, Debug, Deserialize)]
pub struct TurnRestriction {
    #[serde(rename = "d")]
    pub direction: i8,
    pub restriction: String,
    pub to: Option<u64>,
}

/// Узел дороги.
#[derive(Clone, Debug)]
pub struct RuleNode {
    pub x: f64,
    pub y: f64,
    pub id: u64,
    pub one_way: i8,
    /// В какую сторону отсюда въезда нет, 0: запрета нет.
    pub no_entry: i8,
    /// Где остановиться перед узлом, метры.
    pub setback: Option<f64>,
    pub restrictions: Vec<TurnRestriction>,
}

#[derive(Clone, Debug)]
pub struct RoadRules {
    /// Номер дороги в OpenStreetMap.
    pub id: u64,
    /// 1 по порядку точек, -1 против, 0 в обе стороны, `None` неизвестно.
    pub direction: Option<i8>,
    /// Сколько полос по порядку точек и против.
    pub lanes: Option<LaneCounts>,
    pub turn_forward: Option<String>,
    pub turn_backward: Option<String>,
    /// Полосы для автобусов, по биту на полосу.
    pub bus_forward: u32,
    pub bus_backward: u32,
    pub lines: Option<LaneLines>,
    pub allows_forward: bool,
    pub allows_backward: bool,
    pub nodes: Vec<RuleNode>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaneCounts {
    pub forward: u32,
    pub backward: u32,
}

impl LaneCounts {
    pub fn total(self) -> u32 {
        self.forward + self.backward
    }
}

/// Пешеходный переход.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Crossing {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: f64,
    pub span: f64,
    pub kind: u8,
    /// Чередуются ли белые и жёлтые полосы, 0 или 1.
    pub yellow: u8,
    pub slope: f64,
}

/// Дорожный знак: вид, место и сколько метров перед ним свободно.
#[derive(Clone, Debug, Deserialize)]
pub struct RoadSign {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: f64,
    pub key: String,
    pub space: f64,
}

/// Светофор в узле действует для одного направления.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct RoadSignal {
    pub x: f64,
    pub y: f64,
    pub direction: i8,
}

/// Знаки, переходы и светофоры дороги.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct RoadControls {
    pub crossings: Vec<Crossing>,
    pub signs: Vec<RoadSign>,
    pub signals: Vec<RoadSignal>,
}

#[derive(Deserialize)]
struct RouteNode(f64, f64, u64, i8, i8, Option<Vec<TurnRestriction>>, Option<f64>);

/// Строка `routes.json` об одной дороге.
#[derive(Deserialize)]
struct RouteRecord(
    usize,
    u64,
    Option<i8>,
    Option<u32>,
    Option<u32>,
    Option<String>,
    Option<String>,
    u8,
    Vec<RouteNode>,
    u32,
    u32,
    Option<LaneLines>,
);

#[derive(Deserialize)]
struct RouteFile {
    records: Vec<RouteRecord>,
    plan: BTreeMap<usize, RoadControls>,
}

/// Раздаёт дорогам правила, знаки и число полос.
pub(crate) fn attach_rules(roads: &mut [Road], bytes: &[u8]) -> Result<(), BadPack> {
    let file: RouteFile = serde_json::from_slice(bytes).map_err(|error| BadPack(format!("правила движения: {error}")))?;
    let unknown = |index| BadPack(format!("правила движения: нет дороги {index}"));
    for (index, controls) in file.plan {
        roads.get_mut(index).ok_or_else(|| unknown(index))?.controls = controls;
    }
    for record in file.records {
        let RouteRecord(
            index,
            id,
            direction,
            forward,
            backward,
            turn_forward,
            turn_backward,
            mask,
            nodes,
            bus_forward,
            bus_backward,
            lines,
        ) = record;
        let road = roads.get_mut(index).ok_or_else(|| unknown(index))?;
        let lanes = forward.map(|forward| LaneCounts { forward, backward: backward.unwrap_or(0) });
        if let Some(direction) = direction {
            road.is_one_way = direction != 0;
        }
        if let Some(lanes) = lanes {
            road.lane_count = lanes.total();
            // край дороги остаётся где был, если новые полосы не выходят невозможно узкими
            road.width = js::max(road.width, f64::from(road.lane_count) * 2.8);
        }
        let node = |RouteNode(x, y, id, one_way, no_entry, restrictions, setback)| RuleNode {
            x,
            y,
            id,
            one_way,
            no_entry,
            setback,
            restrictions: restrictions.unwrap_or_default(),
        };
        road.rules = Some(RoadRules {
            id,
            direction,
            lanes,
            turn_forward,
            turn_backward,
            bus_forward,
            bus_backward,
            lines,
            allows_forward: mask & 1 != 0,
            allows_backward: mask & 2 != 0,
            nodes: nodes.into_iter().map(node).collect(),
        });
    }
    Ok(())
}

/// Проезд по дороге в одну сторону.
#[derive(Clone, Copy, Debug)]
pub struct Lane<'a> {
    pub road: &'a Road,
    /// 1 по порядку точек, -1 против.
    pub direction: i8,
    pub lane_count: u32,
}

/// Участок, с которого или на который сворачивают.
#[derive(Clone, Copy, Debug)]
pub struct TurnSide<'a> {
    pub road: &'a Road,
    pub direction: i8,
    /// Номер участка между узлами: разворот это возврат на тот же участок.
    pub edge: usize,
}

impl Road {
    pub fn permits(&self, direction: i8) -> bool {
        match &self.rules {
            None => direction > 0 || !self.is_one_way,
            Some(rules) if direction > 0 => rules.allows_forward,
            Some(rules) => rules.allows_backward,
        }
    }

    /// Разрешённые направления, первым то, что просили.
    pub fn directions(&self, preferred: i8) -> impl Iterator<Item = i8> + '_ {
        [preferred, -preferred].into_iter().filter(|&direction| self.permits(direction))
    }

    /// Сдвиг середины полосы от оси влево. Полоса 0 самая правая.
    pub fn lane_offset(&self, direction: i8, lane: f64) -> f64 {
        let d = f64::from(direction);
        let count = f64::from(self.lane_count);
        let inset = self.rules.as_ref().and_then(|rules| rules.lines.as_ref()?.inset).unwrap_or(0.0);
        if inset != 0.0 {
            return d * ((self.width - inset) * (lane + 0.5) / count - self.width / 2.0);
        }
        d * self.width * ((lane + 0.5) / count - 0.5)
    }

    fn node_at(&self, x: f64, y: f64, is_end: bool) -> Option<&RuleNode> {
        let nodes = &self.rules.as_ref()?.nodes;
        let endpoint = if is_end { nodes.last() } else { nodes.first() }?;
        let is_here = |node: &&RuleNode| node.x == x && node.y == y;
        Some(endpoint).filter(is_here).or_else(|| nodes.iter().find(is_here))
    }
}

impl Lane<'_> {
    /// Ближайшая к желаемой полоса, где такой машине можно ехать. Меньше нуля: полоса не выбрана.
    pub fn allowed_lane(&self, preferred: i32, is_bus: bool) -> i32 {
        let mask = self.road.rules.as_ref().map_or(0, |rules| if self.direction > 0 { rules.bus_forward } else { rules.bus_backward });
        if mask == 0 || preferred < 0 {
            return preferred;
        }
        let allowed = (0..self.lane_count as i32).filter(|lane| (mask & 1 << lane != 0) == is_bus);
        allowed.min_by_key(|lane| (lane - preferred).abs()).unwrap_or(preferred)
    }

    /// Насколько этот поворот уместен с полосы: 1, если стрелки его разрешают или их нет. `to` это конец участка, `angle` поворот влево.
    pub fn turn_preference(&self, lane: i32, to: [f64; 2], angle: f64) -> f64 {
        let Some(rules) = &self.road.rules else { return 1.0 };
        let is_forward = self.direction > 0;
        let turns = if is_forward { &rules.turn_forward } else { &rules.turn_backward };
        let Some(turns) = turns.as_deref().filter(|turns| !turns.is_empty() && lane >= 0) else { return 1.0 };
        let end = if is_forward { self.road.last_point() } else { self.road.first_point() };
        if end != to {
            return 1.0;
        }
        let arrows = (self.lane_count as i32 - 1 - lane).try_into().ok().and_then(|index: usize| turns.split('|').nth(index));
        let Some(arrows) = arrows.filter(|arrows| !arrows.is_empty() && *arrows != "none" && !arrows.contains("merge_to")) else {
            return 1.0;
        };
        let movement = if angle.abs() < 0.45 {
            "through"
        } else if angle > 0.0 {
            "left"
        } else {
            "right"
        };
        let matches = |arrow: &str| arrow.strip_suffix(movement).is_some_and(|rest| rest.is_empty() || rest.ends_with('_'));
        if arrows.split(';').any(matches) { 1.0 } else { 0.001 }
    }
}

/// Можно ли свернуть с одного участка на другой в точке `at`.
pub fn is_turn_allowed(from: TurnSide<'_>, to: TurnSide<'_>, at: [f64; 2]) -> bool {
    if !from.road.permits(from.direction) || !to.road.permits(to.direction) {
        return false;
    }
    let node = from.road.node_at(at[0], at[1], from.direction > 0);
    let next = to.road.node_at(at[0], at[1], to.direction < 0);
    if let (Some(node), Some(next)) = (node, next)
        && node.id != next.id
    {
        return false;
    }
    if next.is_some_and(|next| next.no_entry == to.direction) {
        return false;
    }
    let Some(node) = node else { return true };
    let way = |road: &Road| road.rules.as_ref().map(|rules| rules.id);
    let (mut has_only, mut is_allowed) = (false, false);
    for rule in &node.restrictions {
        let Some(target) = rule.to.filter(|&target| rule.direction == from.direction && target != 0) else { continue };
        // запрет разворота может называть ту же дорогу по обе стороны узла, проезд прямо это не разворот
        let is_match = Some(target) == way(to.road)
            && (Some(target) != way(from.road) || rule.restriction.ends_with("_u_turn") == (from.edge == to.edge));
        if rule.restriction.starts_with("only_") {
            has_only = true;
            is_allowed |= is_match;
        } else if is_match {
            return false;
        }
    }
    !has_only || is_allowed
}
