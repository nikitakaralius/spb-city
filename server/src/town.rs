use crate::city::{Outcome, SharedCity};
use crate::crates::Crates;
use crate::protocol::{
    Change, ClientMessage, Died, Fired, Left, Patrol, PlayerId, Rammed, Replied, Reply, Roped, ServerMessage, Shot,
    Struck, Take, Welcome, Wounded,
};
use crate::scenario::{Letter, Mail, Scenario, To};
use crate::world::{Limits, World};

/// Общий город: одна комната на всех, без начала и конца.
pub struct Town {
    world: World,
    city: SharedCity,
    crates: Crates,
    mail: Mail,
    tick: u16,
}

impl Town {
    pub fn new(limits: Limits, tick: u16) -> Self {
        Self {
            world: World::new(limits),
            city: SharedCity::default(),
            crates: Crates::default(),
            mail: Mail::default(),
            tick,
        }
    }

    fn shoot(&mut self, id: PlayerId, shot: Shot, now: f64) {
        let Some(harmed) = self.world.shoot(id, &shot, now) else {
            return;
        };
        let Shot {
            weapon,
            caliber,
            quiet,
            rays,
            ..
        } = shot;
        self.mail.send(
            To::Near(id),
            ServerMessage::Fired(Fired {
                id,
                weapon,
                caliber,
                quiet,
                rays,
            }),
        );
        for hurt in harmed.police {
            let wounded = Wounded {
                by: id,
                number: hurt.number,
                damage: hurt.damage,
            };
            self.mail.send(To::One(hurt.owner), ServerMessage::Wounded(wounded));
        }
        for wound in harmed.players {
            let struck = Struck {
                by: id,
                left: wound.left,
            };
            self.mail.send(To::One(wound.victim), ServerMessage::Struck(struck));
            if wound.left == 0 {
                let died = Died {
                    id: wound.victim,
                    by: id,
                    weapon,
                };
                self.mail.send(To::All, ServerMessage::Died(died));
            }
        }
    }

    /// Не вышло сменить: игрок всё равно узнаёт, как в городе на самом деле.
    fn change(&mut self, id: PlayerId, change: Change, now: f64) {
        let to = match self.city.change(id, change, now) {
            Outcome::Changed => To::All,
            Outcome::Kept => To::One(id),
        };
        if let Some(city) = self.city.show() {
            self.mail.send(to, ServerMessage::City(city));
        }
    }

    /// Ящик достаётся первому. Опоздавший узнаёт, кто его опередил.
    fn take(&mut self, id: PlayerId, cell: &Take, now: f64) {
        let near = |place| Crates::is_near(cell, place);
        if !self.world.on_foot(id, now).is_some_and(near) {
            return;
        }
        match self.crates.take(id, cell, now) {
            Ok(taken) => self.mail.send(To::All, ServerMessage::Taken(taken)),
            Err(taken) => self.mail.send(To::One(id), ServerMessage::Taken(taken)),
        }
    }
}

impl Scenario for Town {
    fn join(&mut self, name: &str, now: f64) -> Option<Welcome> {
        let people = self.world.people();
        let person = self.world.join(name)?;
        let id = person.id;
        self.mail.send(To::Others(id), ServerMessage::Joined(person));
        Some(Welcome {
            id,
            time: now,
            tick: self.tick,
            back: false,
            people,
            city: self.city.show().into_iter().collect(),
            crates: self.crates.taken(now),
        })
    }

    fn leave(&mut self, id: PlayerId, _: f64) {
        if self.world.leave(id) {
            self.mail.send(To::All, ServerMessage::Left(Left { id }));
        }
        if self.world.count() == 0 {
            self.city.forget();
        }
    }

    fn receive(&mut self, id: PlayerId, message: ClientMessage, now: f64) {
        match message {
            ClientMessage::Move(motion) => {
                self.world.travel(id, motion, now);
            }
            ClientMessage::Shoot(shot) => self.shoot(id, shot, now),
            ClientMessage::Harm(harm) => self.world.harm(id, harm.left, now),
            ClientMessage::Change(change) => self.change(id, change, now),
            ClientMessage::Police(force) => {
                if let Some(officers) = self.world.police(id, force.officers, now) {
                    self.mail
                        .send(To::Near(id), ServerMessage::Police(Patrol { id, officers }));
                }
            }
            ClientMessage::Wanted(wanted) => self.world.wanted(id, wanted.stars),
            ClientMessage::Reply(Reply { number, ray }) => {
                if self.world.fires(id, number, &ray) {
                    self.mail
                        .send(To::Near(id), ServerMessage::Replied(Replied { id, number, ray }));
                }
            }
            ClientMessage::Ram(ram) => {
                if self.world.rams(id, &ram, now) {
                    self.mail
                        .send(To::One(ram.target), ServerMessage::Rammed(Rammed::from(id, ram)));
                }
            }
            ClientMessage::Rope(rope) => {
                if self.world.ropes(id, &rope, now) {
                    self.mail.send(To::Near(id), ServerMessage::Roped(Roped { id, rope }));
                }
            }
            ClientMessage::Take(cell) => self.take(id, &cell, now),
            _ => {}
        }
    }

    fn step(&mut self, _: f64) {}

    fn mail(&mut self) -> Vec<Letter> {
        self.mail.take()
    }

    fn place_rider(&mut self, id: PlayerId, position: crate::protocol::Motion, now: f64) {
        self.world.travel(id, position, now);
    }

    fn world(&self) -> &World {
        &self.world
    }
}
