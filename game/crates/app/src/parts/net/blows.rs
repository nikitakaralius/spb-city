//! Удары машин из двух разных игр: о каждом рассказывает та, которая его заметила.

use super::{Net, Session};
use crate::parts::police::Police;
use play::car::ForeignBlows;
use play::net::rams::CarOwner;
use play::net::track::Push;
use play::police::world::CarId;

pub struct Blows<'a> {
    session: &'a mut Session,
    police: &'a Police,
    now: f64,
}

impl Net {
    /// Пусто, если игрок один или сеть сейчас сама шагает.
    pub fn blows<'a>(&'a mut self, police: &'a Police, now: f64) -> Option<Blows<'a>> {
        Some(Blows { session: self.session.as_deref_mut()?, police, now })
    }
}

impl Blows<'_> {
    /// 0 у машины игрока, иначе номер его полицейской. Пусто: эту машину никто не ведёт.
    fn number(&self, own: Option<CarId>) -> Option<u8> {
        let Some(own) = own else { return Some(0) };
        let units = self.police.police.iter().flat_map(|police| police.chase.units());
        units.into_iter().find(|unit| unit.car == own).map(|unit| unit.number)
    }

    fn owner(&self, foreign: CarId) -> Option<CarOwner> {
        self.session.cars.driver_of(foreign).or_else(|| self.session.officers.cars.driver_of(foreign))
    }
}

impl ForeignBlows for Blows<'_> {
    fn is_told(&self, own: Option<CarId>, foreign: CarId) -> bool {
        let pair = self.number(own).zip(self.owner(foreign));
        pair.is_some_and(|(car, other)| self.session.is_settled(car, other, self.now))
    }

    fn tell(&mut self, own: Option<CarId>, foreign: CarId, push: Push) {
        if let Some((car, other)) = self.number(own).zip(self.owner(foreign)) {
            self.session.struck(car, other, push, self.now);
        }
    }
}
