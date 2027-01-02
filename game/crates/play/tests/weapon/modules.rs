use play::weapon::aim::AimView;
use play::weapon::catalog::Weapon;
use play::weapon::modules::{Assembled, ModulePart, Modules, Side, Stash, rack, standard_magazine, standard_parts};
use play::weapon::names::{Find, Part, Slot, WeaponName};
use play::weapon::projection::Placing;
use play::weapon::reload::{MagazinePlace, Plan, Reload};
use shared::digest::{Dice, Digest};
use shared::math::Vec3;

use crate::support::matches_reference;

fn flags<const N: usize>(digest: &mut Digest, flags: [bool; N]) {
    digest.numbers(&flags.map(|flag| f64::from(u8::from(flag))));
}

fn join(names: impl IntoIterator<Item = &'static str>) -> String {
    names.into_iter().collect::<Vec<_>>().join(",")
}

fn parts(list: &[Part]) -> String {
    join(list.iter().map(|part| part.key()))
}

fn push_all(into: &mut Vec<f64>, points: &[Vec3]) {
    into.extend(points.iter().flat_map(|point| point.to_array()));
}

fn digest_plan(digest: &mut Digest, plan: &Plan) {
    digest.number(plan.duration);
    for step in &plan.steps {
        digest.number(step.at).text(step.sound.map_or("", |sound| sound.key()));
        let nudge = step.nudge.unwrap_or_default();
        let look = nudge.view;
        digest.numbers(&[
            nudge.back,
            nudge.lift,
            nudge.side,
            nudge.pitch,
            nudge.yaw,
            nudge.roll,
            look.pitch,
            look.yaw,
            look.roll,
            look.zoom,
        ]);
        let drop = step.drop.map_or(Vec::new(), |drop| [drop.velocity.to_array(), drop.spin.to_array()].concat());
        digest.numbers(&drop);
        flags(digest, [step.load, step.unlock, step.pump]);
    }
    let mut now = -0.05;
    while now < plan.duration + 0.1 {
        let pose = plan.pose(now);
        let mut numbers = Vec::new();
        for Placing { shift, turn } in [pose.gun, pose.hand] {
            push_all(&mut numbers, &[shift, turn]);
        }
        let magazine = match pose.magazine {
            MagazinePlace::Fitted => "fitted",
            MagazinePlace::Held => "held",
            MagazinePlace::Gone => "none",
        };
        digest.numbers(&numbers).text(magazine);
        digest.numbers(pose.slide.as_slice());
        now += 0.037;
    }
}

fn digest_reload(digest: &mut Digest, reload: Reload) {
    for (dry, count) in [(false, 1), (false, 3), (true, 7)] {
        digest_plan(digest, &reload.plan(dry, count));
    }
}

fn digest_view(digest: &mut Digest, view: AimView) {
    let AimView { sight, window, distance, time, zoom, kick, reticle, lens } = view;
    digest.numbers(&[sight.x, sight.y, sight.z, window[0], window[1], distance, time, zoom, kick]);
    digest.numbers(&reticle.map_or(Vec::new(), |reticle| vec![reticle.size, reticle.dot, reticle.ring]));
    digest.numbers(&lens.map_or(Vec::new(), |lens| vec![lens.radius, f64::from(u8::from(lens.etched))]));
}

fn digest_weapon(digest: &mut Digest, gun: &Weapon) {
    let flag = |flag: bool| f64::from(u8::from(flag));
    let [near, far, least] = gun.falloff;
    digest.text(gun.title);
    digest.numbers(&[
        flag(gun.automatic),
        gun.interval,
        gun.damage,
        gun.range.unwrap_or(0.0),
        near,
        far,
        least,
        gun.capacity.into(),
        gun.reserve.into(),
        flag(gun.bolt_locks),
        flag(gun.pump),
        gun.pellets.unwrap_or(0).into(),
    ]);
    digest.numbers(&gun.cycle.map_or(Vec::new(), |cycle| vec![cycle.time, cycle.delay, cycle.eject, cycle.push]));
    let mut bolt = Vec::new();
    if let Some(reach) = gun.bolt {
        push_all(&mut bolt, &[reach.reach, reach.axis]);
        bolt.push(reach.turn);
    }
    digest.numbers(&bolt);
    let mut body = Vec::new();
    push_all(&mut body, &[gun.at, gun.turn, gun.muzzle]);
    body.extend([gun.slide_travel, gun.climb, gun.spread, gun.flash]);
    push_all(&mut body, &[gun.port]);
    body.extend([gun.toss, gun.smoke.heat, gun.smoke.puffs.into()]);
    digest.numbers(&body);
    let mut hands = vec![gun.punch, gun.force];
    push_all(&mut hands, &[gun.hand, gun.grip, gun.grab]);
    hands.push(flag(gun.quiet));
    digest.numbers(&hands);
    digest
        .text(gun.voice.map_or("", WeaponName::key))
        .text(gun.caliber.map_or("", |one| one.key()))
        .text(gun.barrel.map_or("", |one| one.key()));
    digest_reload(digest, gun.reload);
}

fn digest_build(digest: &mut Digest, modules: &Modules, name: WeaponName) {
    let built = modules.of(name);
    let Assembled { factors, weapon, view, parts: details, moved, hand_back, points, idle, riders, hand, magazine } = &*built;
    digest.numbers(&[
        factors.climb,
        factors.kick,
        factors.cone,
        factors.hip,
        factors.sway,
        factors.flash,
        factors.aim_time,
        factors.reload,
        factors.pace,
        factors.reach,
    ]);
    digest_weapon(digest, weapon);
    digest_view(digest, *view);
    digest.text(&parts(details)).text(&parts(riders)).text(&join(idle.iter().map(|slot| slot.key())));
    digest.text(hand.key()).text(magazine.key()).text(modules.title(name));
    digest.number(*hand_back);
    for (part, by) in moved {
        digest.text(part.key()).number(*by);
    }
    for (slot, point) in points {
        digest.text(slot.key()).numbers(&point.to_array());
    }
}

#[test]
fn racks_every_weapon_offer_same_modules() {
    // Arrange
    let side = |side: Side| match side {
        Side::Up => "up",
        Side::Down => "down",
        Side::Left => "left",
        Side::Right => "right",
        Side::Corner => "corner",
    };

    // Act
    let actual = WeaponName::ALL.iter().map(|&name| {
        let mut digest = Digest::new();
        digest.text(&parts(&standard_parts(name))).text(standard_magazine(name).key());
        for (slot, row) in rack(name) {
            digest.text(slot.key()).text(row.title).text(side(row.side)).numbers(&row.at.to_array());
            for option in &row.options {
                let part = match option.part {
                    ModulePart::BuiltIn => "",
                    ModulePart::Nothing => "-",
                    ModulePart::Detail(part) => part.key(),
                };
                digest.text(option.name.key()).text(&option.title).text(part).text(option.hand.map_or("", |hand| hand.key()));
                digest.numbers(option.tip.as_slice());
                flags(&mut digest, [option.behind, option.is_magazine, option.rides]);
                digest.text(option.icon.map_or("", |icon| icon.part.key())).number(option.icon.map_or(0.0, |icon| icon.above));
                digest.text(&option.good.join(",")).text(&option.bad.join(","));
            }
        }
        (name.key().to_owned(), digest)
    });

    // Assert
    matches_reference("rack", actual);
}

#[test]
fn fit_every_single_module_changes_weapon_as_before() {
    // Arrange
    let every = WeaponName::ALL
        .iter()
        .flat_map(|&name| rack(name).iter().flat_map(move |(&slot, row)| row.options.iter().map(move |option| (name, slot, option.name))));

    // Act
    let actual = every.map(|(name, slot, option)| {
        let mut modules = Modules::default();
        modules.fit(name, slot, option);
        let mut digest = Digest::new();
        digest_build(&mut digest, &modules, name);
        (format!("{} {} {}", name.key(), slot.key(), option.key()), digest)
    });

    // Assert
    matches_reference("single", actual);
}

#[test]
fn fit_random_modules_builds_same_weapons() {
    // Arrange
    let build = |&name: &WeaponName| {
        let (mut modules, mut dice, mut digest) = (Modules::default(), Dice::new(77), Digest::new());
        for _ in 0..60 {
            let rows: Vec<Slot> = rack(name).keys().copied().collect();
            let slot = rows[dice.below(rows.len() as u32) as usize];
            let options = &rack(name)[&slot].options;
            modules.fit(name, slot, options[dice.below(options.len() as u32) as usize].name);
            digest_build(&mut digest, &modules, name);
        }
        (name.key().to_owned(), digest)
    };

    // Act
    let actual = WeaponName::ALL.iter().map(build);

    // Assert
    matches_reference("mixed", actual);
}

#[test]
fn stash_random_finds_open_same_modules() {
    // Arrange
    let (mut dice, mut digest) = (Dice::new(78), Digest::new());
    let flag = |flag: bool| f64::from(u8::from(flag));

    // Act
    for round in 0..40 {
        let mut stash = Stash::new(round % 10 == 9);
        let modules = Modules::default();
        for _ in 0..=dice.below(8) {
            stash.add(Find::ALL[dice.below(Find::ALL.len() as u32) as usize]);
            let name = WeaponName::ALL[dice.below(WeaponName::ALL.len() as u32) as usize];
            digest.number(flag(stash.has_news(name)));
            if dice.below(3) == 0 {
                stash.look(name);
            }
            for &one in WeaponName::ALL {
                digest.number(flag(stash.has_news(one)));
                let spare: Vec<String> =
                    stash.spare(one, modules.fitted(one)).iter().map(|(slot, option)| format!("{}:{}", slot.key(), option.key())).collect();
                digest.text(&spare.join(","));
                for (&slot, row) in rack(one) {
                    row.options.iter().for_each(|option| _ = digest.number(flag(stash.has(one, slot, option.name))));
                }
            }
        }
    }

    // Assert
    matches_reference("stash", [("finds".to_owned(), digest)]);
}
