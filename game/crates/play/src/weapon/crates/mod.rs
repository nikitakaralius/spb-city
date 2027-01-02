//! Ящики с оружием: у каждого своя клетка города. В городе открытый пустует, пока не выйдет срок.
//! В бою что лежит в ящиках, говорит сервер, вещи забирают по одной, и пустой ящик пропадает.

mod grid;
mod sealed;

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use shared::js;
use shared::math::clamp;

pub use grid::{BATTLE, CITY, Cell, CrateKind, Grid, Place, Streets, arms_in, chance, found};

use crate::weapon::names::WeaponName;
use crate::weapon::pack::Pack;

const REMEMBERED: usize = 400;
const GROWTH: f64 = 330.0;

/// Что лежит в ящике боя.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stock {
    pub number: u32,
    pub pack: Pack,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crate {
    pub cell: Cell,
    pub place: Place,
    /// Что в нём, а если вещей несколько, то главная.
    pub kind: CrateKind,
    /// Только в бою.
    pub stock: Option<Stock>,
}

struct Rules {
    grid: Grid,
    /// Сколько клеток видно в каждую сторону.
    around: i32,
    /// Дальше этого ящик слишком мал, чтобы рисовать его целиком.
    visible: f64,
}

const CITY_RULES: Rules = Rules { grid: CITY, around: 2, visible: f64::INFINITY };
const BATTLE_RULES: Rules = Rules { grid: BATTLE, around: 5, visible: 100.0 };

#[derive(Clone)]
pub struct Crates {
    rules: &'static Rules,
    is_battle: bool,
    known: IndexMap<Cell, Option<Crate>>,
    empty_until: HashMap<Cell, f64>,
    stocks: IndexMap<Cell, Stock>,
    cells: Vec<Cell>,
    center: Option<Cell>,
    near: Vec<Cell>,
    time: f64,
}

pub fn distance_to([x, y]: [f64; 2], place: &Place) -> f64 {
    js::hypot(&[place.x - x, place.y - y])
}

impl Crates {
    pub fn new(is_battle: bool) -> Self {
        Self {
            rules: if is_battle { &BATTLE_RULES } else { &CITY_RULES },
            is_battle,
            known: IndexMap::new(),
            empty_until: HashMap::new(),
            stocks: IndexMap::new(),
            cells: Vec::new(),
            center: None,
            near: Vec::new(),
            time: 0.0,
        }
    }

    /// Сколько ящиков одного вида может быть видно сразу.
    pub fn limit(&self) -> usize {
        (self.rules.around * 2 + 1).pow(2) as usize
    }

    pub fn is_full(&self, cell: Cell) -> bool {
        if self.is_battle {
            self.stocks.get(&cell).is_some_and(|stock| !stock.pack.is_empty())
        } else {
            self.empty_until.get(&cell).is_none_or(|&until| until <= self.time)
        }
    }

    fn create(&self, map: &dyn Streets, cell: Cell) -> Option<Crate> {
        let stock = self.stocks.get(&cell).cloned();
        if self.is_battle && stock.is_none() {
            return None;
        }
        let place = self.rules.grid.place_crate(map, cell)?;
        let kind = stock.as_ref().map_or_else(|| CrateKind::Weapon(arms_in(cell)), |stock| stock.pack.main());
        Some(Crate { cell, place, kind, stock })
    }

    /// Ящик клетки. `None`: ставить негде.
    pub fn at(&mut self, map: &dyn Streets, cell: Cell) -> Option<&Crate> {
        if !self.known.contains_key(&cell) {
            let created = self.create(map, cell);
            self.known.insert(cell, created);
        }
        self.known[&cell].as_ref()
    }

    fn look_around(&mut self, [x, y]: [f64; 2]) {
        let here = self.rules.grid.cell_at(x, y);
        if self.center == Some(here) {
            return;
        }
        self.center = Some(here);
        self.cells = self.rules.grid.cells_around(x, y, self.rules.around);
        if self.known.len() > REMEMBERED {
            let needed: HashSet<&Cell> = self.cells.iter().collect();
            self.known.retain(|cell, _| needed.contains(cell));
        }
    }

    /// Поиск места дорогой, поэтому за кадр добавляется не больше одной клетки. `now`: миллисекунды.
    pub fn step(&mut self, now: f64, player: [f64; 2], map: &dyn Streets) {
        self.time = now;
        self.look_around(player);
        if let Some(&fresh) = self.cells.iter().find(|cell| !self.known.contains_key(*cell)) {
            self.at(map, fresh);
        }
        self.near =
            self.cells.iter().copied().filter(|&cell| matches!(self.known.get(&cell), Some(Some(_))) && self.is_full(cell)).collect();
    }

    /// Полные ящики вокруг, ближние клетки впереди.
    pub fn all(&self) -> impl Iterator<Item = &Crate> {
        self.near.iter().filter_map(|cell| self.known.get(cell)?.as_ref())
    }

    /// Ящик города открыт на `wait` миллисекунд.
    pub fn open(&mut self, cell: Cell, wait: f64) {
        self.empty_until.insert(cell, self.time + wait);
        self.forget_empty();
    }

    fn forget_empty(&mut self) {
        let mut near = std::mem::take(&mut self.near);
        near.retain(|&cell| self.is_full(cell));
        self.near = near;
    }

    /// Что где лежит в этом бою.
    pub fn fill(&mut self, list: impl IntoIterator<Item = (Cell, Stock)>) {
        self.stocks = list.into_iter().collect();
        self.settle();
    }

    /// Ящик боя с этим номером, если в нём ещё что-то есть и он рядом.
    pub fn get(&self, number: u32) -> Option<&Crate> {
        self.all().find(|found| found.stock.as_ref().is_some_and(|stock| stock.number == number))
    }

    /// Из ящика боя забрали `got` и оставили в нём оружие `left`. `false`: такого ящика нет.
    pub fn lift(&mut self, number: u32, got: &Pack, left: Option<WeaponName>) -> bool {
        let Some((cell, stock)) = self.stocks.iter_mut().find(|(_, stock)| stock.number == number) else { return false };
        stock.pack = stock.pack.exchange(got, left);
        if let Some(Some(known)) = self.known.get_mut(cell) {
            known.kind = stock.pack.main();
            known.stock = Some(stock.clone());
        }
        self.forget_empty();
        true
    }

    /// Искать места заново: дома дальних кварталов грузятся не сразу, а стоять ящики должны у всех одинаково.
    pub fn settle(&mut self) {
        self.known.clear();
        self.near.clear();
    }

    /// Все ящики города снова полны, ящиков боя ещё нет.
    pub fn reset(&mut self) {
        self.empty_until.clear();
        self.stocks.clear();
        self.settle();
    }

    /// Насколько ящик вырос: открытый появляется снова понемногу.
    pub fn size_of(&self, cell: Cell) -> f64 {
        let until = self.empty_until.get(&cell).copied().unwrap_or(-GROWTH);
        clamp((self.time - until) / GROWTH, 0.05, 1.0)
    }

    /// Ящики, которые видно целиком, и доля их полного размера.
    pub fn drawn(&self, player: [f64; 2]) -> impl Iterator<Item = (&Crate, f64)> {
        self.all().filter(move |one| distance_to(player, &one.place) < self.rules.visible).map(|one| (one, self.size_of(one.cell)))
    }
}
