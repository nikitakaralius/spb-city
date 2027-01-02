//! Один кадр оружия снизу вверх: следы пуль, дым, оружие, рука, метка прицела, падающие магазины, вспышка.

use shared::js::clamp;
use shared::math::Vec3;
use shared::random::Random;

use super::aim::{AimView, reticle_at};
use super::catalog::{Weapon, v, weapon as catalog_weapon};
use super::city::Sight;
use super::light::GunLight;
use super::modules::Assembled;
use super::names::{Part, WeaponName};
use super::parts::{FallenMagazine, PartPlace, Places, place_fallen_magazine, place_free_hand, place_parts};
use super::pose::Stance;
use super::projection::{GunLens, Placing};
use super::quads::{Flash, Sprite, Tracer, flash_quads, lens_quad, reticle_quad, tracer_quads};
use super::reload::MagazinePlace;
use super::smoke::{Smoke, SmokeView, puff_quads, wisp_quads};
use super::trigger::Trigger;

/// Какой краской рисуются спрайты.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpriteKind {
    Glow,
    /// Свечения не видно там, где его закрывает оружие.
    HiddenGlow,
    SoftSmoke,
    Smoke,
    Reticle,
    /// Окуляр стирает оружие под собой, поэтому сквозь него видно игру.
    Lens,
}

/// Деталь оружия, какой её надо нарисовать.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnPart {
    pub weapon: WeaponName,
    pub part: Part,
    pub held: Placing,
    pub place: PartPlace,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GunDraw {
    Part(DrawnPart),
    Sprites(SpriteKind, Vec<Sprite>),
}

/// Кадр оружия. Рисуется по порядку.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub lens: GunLens,
    pub light: GunLight,
    /// Насколько оружие освещено вспышкой.
    pub flash: f64,
    pub draws: Vec<GunDraw>,
}

/// Что видно в этом кадре.
pub struct Frame<'a> {
    pub name: WeaponName,
    pub trigger: &'a Trigger,
    pub tracers: &'a [Tracer],
    pub built: &'a Assembled,
    pub stance: &'a Stance,
    pub held: Placing,
    pub magazine: MagazinePlace,
    /// Левая рука отпустила оружие и машет: где и насколько.
    pub free_hand: (Placing, f64),
    pub aim: f64,
    pub smoke: &'a Smoke,
    pub fallen: &'a [FallenMagazine],
}

const LENS_OPENS: [f64; 2] = [0.5, 0.85];

/// Деталь магазина зависит от модуля, а сдвигают её одинаково.
fn fit_modules(mut gun: Places, built: &Assembled) -> Places {
    let placed = gun.shift_remove(&Part::Magazine).flatten();
    let slide = gun.get(&Part::Slide).copied().flatten();
    for &part in &built.parts {
        let moved = built.moved.get(&part).copied().unwrap_or(0.0);
        let still = PartPlace { shift: v(0.0, 0.0, moved), ..PartPlace::default() };
        gun.insert(part, if built.riders.contains(&part) { slide } else { Some(still) });
    }
    gun.insert(built.magazine, placed);
    gun
}

/// Рука нарисована у обычного цевья, а держит короткое. Без своей точки вращения рука вертится вокруг начала.
fn hand_back(place: PartPlace, by: f64, has_pivot: bool) -> PartPlace {
    let pivot = if has_pivot { place.pivot + v(0.0, 0.0, -by) } else { place.pivot };
    PartPlace { shift: place.shift + v(0.0, 0.0, by), pivot, ..place }
}

impl Frame<'_> {
    fn part(&self, held: Placing, part: Part, place: PartPlace) -> GunDraw {
        GunDraw::Part(DrawnPart { weapon: self.name, part, held, place })
    }

    fn draw_gun(&self, draws: &mut Vec<GunDraw>) {
        let weapon = &self.built.weapon;
        let (gun, hand) = place_parts(weapon, self.trigger, self.stance, self.magazine);
        let gun = fit_modules(gun, self.built);
        draws.extend(gun.into_iter().filter_map(|(part, place)| Some(self.part(self.held, part, place?))));
        let (free, share) = self.free_hand;
        let grasp = if share > 0.01 {
            let (held, place) = place_free_hand(weapon, &self.held, &self.stance.hand, &free, share);
            Some((held, place, false))
        } else {
            hand.map(|place| (self.held, place, true))
        };
        if let Some((held, place, has_pivot)) = grasp {
            draws.push(self.part(held, self.built.hand, hand_back(place, self.built.hand_back, has_pivot)));
        }
    }

    fn reticle(&self, view: &AimView, lens: GunLens) -> Option<GunDraw> {
        let reticle = view.reticle?;
        let at = reticle_at(view.window, self.held.point(view.sight), self.held.forward(), self.aim)?;
        Some(GunDraw::Sprites(SpriteKind::Reticle, reticle_quad(at, reticle, lens).to_vec()))
    }

    /// Окуляр прозрачен: сквозь него виден город, приближенный камерой.
    fn scope(&self, view: &AimView, lens: GunLens) -> Option<GunDraw> {
        let [from, to] = LENS_OPENS;
        let open = clamp((self.aim - from) / (to - from), 0.0, 1.0);
        let center = self.held.point(view.sight);
        let at = reticle_at(view.window, center, self.held.forward(), self.aim).filter(|_| open > 0.0)?;
        let mark = [at.x - center.x, at.y - center.y];
        Some(GunDraw::Sprites(SpriteKind::Lens, lens_quad(center, view.lens?, mark, open, lens).to_vec()))
    }

    fn flash(&self, weapon: &Weapon, lens: GunLens, random: &mut dyn Random) -> GunDraw {
        let size = weapon.flash * (1.0 - 0.45 * self.aim) * (0.75 + random.unit() * 0.5);
        let flash = Flash { center: self.held.point(weapon.muzzle), size, turn: self.stance.flash_turn, strength: self.stance.flash };
        let kind = if self.aim > 0.5 { SpriteKind::HiddenGlow } else { SpriteKind::Glow };
        GunDraw::Sprites(kind, flash_quads(flash, lens))
    }

    /// Случай нужен только вспышке.
    pub fn picture(&self, sight: &Sight, random: &mut dyn Random) -> Picture {
        let (lens, aspect) = (sight.screen.gun_lens(), sight.screen.aspect());
        let light = GunLight::new(&sight.camera, sight.sun, sight.sky);
        let to_clip = |point: Vec3| sight.camera.to_clip(point);
        let mut draws = Vec::new();

        let tracers: Vec<Sprite> = self.tracers.iter().filter_map(|&tracer| tracer_quads(tracer, &to_clip, aspect)).flatten().collect();
        draws.push(GunDraw::Sprites(SpriteKind::Glow, tracers));
        let smoke = SmokeView { to_clip: &to_clip, zoom: sight.zoom(), aspect };
        draws.push(GunDraw::Sprites(SpriteKind::SoftSmoke, puff_quads(&self.smoke.puffs, &smoke, light.smoke_color())));
        draws.push(GunDraw::Sprites(SpriteKind::Smoke, wisp_quads(&self.smoke.wisps, &smoke, light.smoke_color())));

        self.draw_gun(&mut draws);
        let view = &self.built.view;
        draws.extend(if view.lens.is_some() { self.scope(view, lens) } else { self.reticle(view, lens) });
        for fallen in self.fallen {
            let (held, place) = place_fallen_magazine(&catalog_weapon(fallen.name), fallen);
            draws.push(GunDraw::Part(DrawnPart { weapon: fallen.name, part: fallen.part, held, place }));
        }
        if self.stance.flash > 0.0 {
            draws.push(self.flash(&self.built.weapon, lens, random));
        }
        draws.retain(|draw| !matches!(draw, GunDraw::Sprites(_, sprites) if sprites.is_empty()));
        Picture { lens, light, flash: self.stance.flash * 3.0, draws }
    }
}
