//! Прицел, патроны, список оружия, аптечки, метка ящика и находка под рукой.

use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::sync::LazyLock;

use play::weapon::hud::{ArmsList, Counter, Hud};
use play::weapon::icons::{MEDKIT, WRENCH, icon};
use play::weapon::names::WeaponName;
use shared::js::{cos, round, sin};

use super::label::Beacon;
use super::prompt::Prompt;
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, DARK, Frame, Icon, Ink, KeyLook, Shadow, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};

const ORANGE: &str = "#ff6a4d";
const GREEN: &str = "#3ddc84";
const GAP: f64 = 10.0;
const TICK: f64 = 12.0;
const OUTLINE: f64 = 1.0;
const RESERVE: Ink = Ink::new(17.0, 600, WHITE);

pub static ARMS: LazyLock<HashMap<WeaponName, Icon>> =
    LazyLock::new(|| WeaponName::ALL.iter().map(|&name| (name, Icon::parse(icon(name)))).collect());
static MEDKIT_ICON: LazyLock<Icon> = LazyLock::new(|| Icon::parse(MEDKIT));
static WRENCH_ICON: LazyLock<Icon> = LazyLock::new(|| Icon::parse(WRENCH));

/// Штрих перекрестья.
#[derive(PartialEq)]
struct Tick;

impl Face for Tick {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [2.0 + OUTLINE * 2.0, TICK + OUTLINE * 2.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, 4.0, TICK + 2.0), 0.0, "rgba(0,0,0,.4)");
        brush.canvas.clear_rect(1.0, 1.0, 2.0, TICK);
        brush.fill(Frame::new(1.0, 1.0, 2.0, TICK), 0.0, WHITE);
    }
}

#[derive(PartialEq)]
struct AmmoFace(Counter);

impl AmmoFace {
    fn inks(&self) -> [Ink; 2] {
        let loaded = if self.0.is_low() { ORANGE } else { WHITE };
        let reserve = if self.0.is_out() { ORANGE } else { "rgba(255,255,255,.7)" };
        [Ink::new(38.0, 700, loaded).spaced(-0.02).with_even_digits(), RESERVE.colored(reserve).with_even_digits()]
    }

    fn texts(&self) -> [String; 2] {
        [self.0.rounds.loaded.to_string(), format!("/ {}", self.0.rounds.reserve)]
    }
}

impl Face for AmmoFace {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let ([loaded, reserve], inks) = (self.texts(), self.inks());
        [ruler.width_of(&loaded, &inks[0]) + 7.0 + ruler.width_of(&reserve, &inks[1]), 38.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let ([loaded, reserve], inks) = (self.texts(), self.inks());
        brush.canvas.set_global_alpha(if self.0.is_reloading { 0.45 } else { 1.0 });
        let width = brush.text(&loaded, 0.0, 19.0, &inks[0]);
        brush.canvas.set_global_alpha(1.0);
        brush.text(&reserve, width + 7.0, 26.0, &inks[1]);
    }
}

/// Место в списке оружия.
#[derive(PartialEq)]
struct SlotFace {
    name: Option<WeaponName>,
    number: usize,
    is_held: bool,
}

impl SlotFace {
    const KEY: f64 = 20.0;

    const fn height(&self) -> f64 {
        match self.name {
            Some(_) if self.is_held => 44.0,
            Some(_) => 28.0,
            None => 22.0,
        }
    }
}

impl Face for SlotFace {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 1.0, blur: 3.0, strength: 0.7 });

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        let width = self.name.map_or(58.0, |name| self.height() * ARMS[&name].size[0] / ARMS[&name].size[1]);
        [width + Self::KEY, self.height()]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        match self.name {
            Some(name) => brush.icon(&ARMS[&name], [0.0, 0.0], height, WHITE),
            None => {
                brush.canvas.set_line_dash(&[4.0, 3.0]);
                brush.border(Frame::new(0.0, 0.0, 58.0, 22.0), 6.0, 1.5, WHITE);
            }
        }
        let ink = Ink::new(12.0, 600, if self.is_held { YELLOW } else { WHITE }).centered();
        brush.text(&self.number.to_string(), width - 5.0, height / 2.0, &ink);
    }
}

#[derive(PartialEq)]
struct KitsFace {
    count: u32,
    is_offered: bool,
}

impl KitsFace {
    const COUNT: Ink = Ink::new(17.0, 700, WHITE).with_even_digits();

    const fn key(&self) -> KeyLook {
        let ground = if self.is_offered { GREEN } else { WHITE };
        KeyLook { ink: Ink::new(14.0, 700, DARK), ground, height: 28.0, padding: 9.0, radius: 7.0 }
    }
}

impl Face for KitsFace {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 1.0, blur: 3.0, strength: 0.5 });

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [8.0 + 22.0 + 8.0 + ruler.width_of(&self.count.to_string(), &Self::COUNT) + 8.0 + 28.0 + 8.0, 44.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        if self.is_offered {
            brush.fill(Frame::new(0.0, 0.0, width, height), 12.0, "rgba(14,16,19,.72)");
        }
        brush.icon(&MEDKIT_ICON, [8.0, 11.0], 22.0, GREEN);
        brush.text(&self.count.to_string(), 38.0, 22.0, &Self::COUNT);
        brush.key("4", width - 36.0, 22.0, &self.key());
    }
}

/// Напоминание про модули.
#[derive(PartialEq)]
struct FitFace {
    is_fresh: bool,
}

impl Face for FitFace {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [17.0 + 8.0 + 26.0, 23.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let (color, ground, letter) = if self.is_fresh { (YELLOW, YELLOW, DARK) } else { (WHITE, "rgba(14,16,19,.72)", WHITE) };
        brush.icon(&WRENCH_ICON, [0.0, 3.0], 17.0, color);
        let look = KeyLook { ink: Ink::new(13.0, 700, letter), ground, height: 23.0, padding: 8.5, radius: 7.0 };
        brush.key("X", 25.0, 11.5, &look);
    }
}

fn show_crosshair(desk: &mut Desk, opacity: f64, gap: f64) {
    let [x, y] = desk.center();
    let gap = round(gap * 10.0) / 10.0 - OUTLINE;
    for side in 0..4u32 {
        let turn = f64::from(side) * FRAC_PI_2;
        let place = Place::new(x + sin(turn) * gap, y - cos(turn) * gap, [0.5, 1.0]).turned(turn).faded(opacity);
        desk.put_one("aim", side as usize, Tick, place);
    }
}

/// Список снизу вверх у правого края.
fn show_arms(desk: &mut Desk, hud: &Hud, list: &ArmsList) {
    let right = desk.width() - 24.0;
    let mut bottom = desk.height() - 28.0;
    if let Some(kits) = hud.kits.filter(|kits| kits.count() > 0) {
        let face = KitsFace { count: kits.count(), is_offered: kits.is_offered };
        bottom = desk.put("kits", face, Place::new(right + 6.0, bottom, [1.0, 1.0])).y - GAP;
    }
    for (index, &name) in list.slots.iter().enumerate().rev() {
        let is_held = name.is_some() && name == list.held;
        let opacity = match name {
            None => 0.35,
            Some(_) if is_held => 1.0,
            Some(_) if list.is_idle => 0.28,
            Some(_) => 0.5,
        };
        let face = SlotFace { name, number: index + 1, is_held };
        bottom = desk.put_one("arms", index, face, Place::new(right, bottom, [1.0, 1.0]).faded(opacity)).y - GAP;
    }
    if let Some(is_fresh) = hud.fit {
        bottom = desk.put("fit", FitFace { is_fresh }, Place::new(right, bottom, [1.0, 1.0])).y - GAP;
    }
    if let Some(counter) = hud.counter {
        desk.put("ammo", AmmoFace(counter), Place::new(right - 20.0, bottom, [1.0, 1.0]));
    }
}

/// Что из оружия видно рядом с открытыми окнами.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cover {
    /// Список оружия и патроны.
    pub has_list: bool,
    /// Метка ящика и находка под рукой.
    pub has_finds: bool,
}

pub fn show(desk: &mut Desk, hud: &Hud, cover: Cover) {
    if hud.is_armed && hud.crosshair.opacity > 0.0 {
        show_crosshair(desk, hud.crosshair.opacity, hud.crosshair.gap);
    }
    if let Some(list) = hud.arms.as_ref().filter(|_| cover.has_list) {
        show_arms(desk, hud, list);
    }
    if !cover.has_finds {
        return;
    }
    if let Some(mark) = &hud.mark {
        let text = format!("{} м", round(mark.distance));
        let face = Beacon { icon: ARMS[&mark.name].clone(), height: 20.0, gap: 4.0, text, color: YELLOW };
        desk.put("crate", face, Place::new(mark.at[0], mark.at[1], [0.5, 1.0]));
    }
    if let Some(loot) = &hud.loot {
        let prompt = if loot.is_ready { Prompt::action("E", loot.text.clone()) } else { Prompt::news(loot.text.clone()) };
        prompt.put(desk, "loot", 0.62);
    }
}
