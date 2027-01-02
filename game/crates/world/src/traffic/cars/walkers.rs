//! Люди, которых машине нельзя задеть.

use std::collections::HashSet;

use shared::js::{cos, sin};

use super::StreetSurroundings;
use super::crosswalks::CrosswalkIndex;

/// Прохожий, каким его видит водитель.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StreetPerson {
    /// Постоянный номер прохожего.
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub speed: f64,
    /// Переходит дорогу.
    pub is_on_road: bool,
    /// Сколько секунд ждёт у края.
    pub wait_time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WalkerKind {
    /// Идёт по дороге: его путь предсказуем.
    Crossing,
    Player,
    /// Ждёт у перехода, пропускать его, если успеваешь.
    Waiting,
    Bystander,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Walker {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub velocity: [f64; 2],
    pub kind: WalkerKind,
}

/// Люди на дороге и рядом с ней.
#[derive(Default)]
pub(super) struct StreetCrowd {
    pub walkers: Vec<Walker>,
    pub bystanders: Vec<Walker>,
}

pub(super) fn collect_walkers(crosswalks: &mut CrosswalkIndex, around: &StreetSurroundings<'_>) -> StreetCrowd {
    let mut crowd = StreetCrowd::default();
    for person in around.people {
        let &StreetPerson { id, x, y, z, yaw, speed, is_on_road, wait_time } = person;
        let (dx, dy) = (sin(yaw), cos(yaw));
        let standing = Walker { x, y, z, velocity: [0.0; 2], kind: WalkerKind::Bystander };
        if is_on_road {
            crowd.walkers.push(Walker { velocity: [dx * speed, dy * speed], kind: WalkerKind::Crossing, ..standing });
        } else if wait_time > 0.5 {
            if crosswalks.is_person_near(id, x, [x + dx * 4.0, y + dy * 4.0]) {
                let spots = [2.4, 4.8, 7.2].map(|distance| Walker {
                    x: x + dx * distance,
                    y: y + dy * distance,
                    kind: WalkerKind::Waiting,
                    ..standing
                });
                crowd.walkers.extend(spots);
            }
        } else {
            crowd.bystanders.push(standing);
        }
    }
    if crosswalks.known_people() > around.people.len() * 2 + 64 {
        let here: HashSet<u32> = around.people.iter().map(|person| person.id).collect();
        crosswalks.forget_except(|person| here.contains(&person));
    }
    let still = |x, y, z, kind| Walker { x, y, z, velocity: [0.0; 2], kind };
    crowd.walkers.extend(around.tram_passengers.iter().map(|&[x, y, z]| still(x, y, z, WalkerKind::Crossing)));
    let viewer = &around.viewer;
    if viewer.is_walking {
        crowd.walkers.push(still(viewer.x, viewer.y, viewer.ground - 0.15, WalkerKind::Player));
    }
    crowd
}
