//! Тяжёлая работа не в потоке кадра. Поручение и ответ это просто данные: их можно отдать потоку, а можно переслать в воркер.

use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::sync::{Arc, OnceLock};

use canvas::Studio;
use city::props::{build_facade_atlas, build_foliage_atlas};
use city::tiles::{CityGenerator, CityPlan};
use shared::city::City;
use wincode::{SchemaRead, SchemaWrite};

use crate::sights::plan::SightsPlan;
use crate::sights::workshop::{Reply, SightsOrder, UnpackOrder, Unpacked, build_sights, unpack};
use crate::town::city_surroundings;

/// Что сделать.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub enum Errand {
    /// рисунки фасадов
    Facades,
    /// рисунок листвы, сторона картинки
    Leaves(u32),
    Sights(SightsOrder),
    Unpack(UnpackOrder),
}

/// Кусок сделанного. У одного поручения их бывает много.
#[derive(Clone, Debug, SchemaRead, SchemaWrite)]
pub enum Done {
    Facades(Vec<u8>),
    Leaves(u32, Vec<u8>),
    Sights(Reply),
    Unpacked(Unpacked),
}

/// Куда отдавать сделанное. None: поручение не удалось. Последний отправитель ушёл: всё сделано.
pub type Answers = Sender<Option<Done>>;

/// Отдаёт поручение исполнителю.
pub type Courier = Rc<dyn Fn(Errand, Answers)>;

/// Получатель ушёл: продолжать незачем.
#[derive(Debug)]
pub struct Abandoned;

fn generator(city: City, studio: &Studio, is_mobile: bool) -> CityGenerator {
    let plan = CityPlan::new(city, city_surroundings(is_mobile, false)).expect("данные районов лежат в самой игре");
    CityGenerator::new(Arc::new(plan), studio.clone())
}

/// Всё, что нужно для такой работы: город и холсты. В каждом воркере своя, у потоков программы общая.
pub struct Office {
    city: Arc<City>,
    studio: Studio,
    is_mobile: bool,
    sights: OnceLock<Arc<SightsPlan>>,
}

impl Office {
    pub fn new(city: Arc<City>, studio: Studio, is_mobile: bool) -> Self {
        Self { city, studio, is_mobile, sights: OnceLock::new() }
    }

    /// Что памятникам нужно от города. Собирается один раз.
    pub fn sights(&self) -> &Arc<SightsPlan> {
        self.sights.get_or_init(|| Arc::new(SightsPlan::new(&self.city, self.is_mobile).expect("данные районов лежат в самой игре")))
    }

    /// Генератор плиток. Собирается не мгновенно, дальше его дешевле копировать.
    pub fn generator(&self) -> CityGenerator {
        generator((*self.city).clone(), &self.studio, self.is_mobile)
    }

    /// То же, но контора закрывается и отдаёт свой город: второй копии он не стоит.
    pub fn into_generator(self) -> CityGenerator {
        generator(Arc::unwrap_or_clone(self.city), &self.studio, self.is_mobile)
    }

    /// Выполняет поручение до конца или пока ответы нужны.
    pub fn carry_out(&self, errand: Errand, hand_over: &mut dyn FnMut(Done) -> Result<(), Abandoned>) -> Result<(), Abandoned> {
        match errand {
            Errand::Facades => hand_over(Done::Facades(build_facade_atlas(&self.studio))),
            Errand::Leaves(side) => hand_over(Done::Leaves(side, build_foliage_atlas(&self.studio, side))),
            Errand::Sights(order) => build_sights(self.sights(), order, &mut |reply| hand_over(Done::Sights(reply))),
            Errand::Unpack(order) => hand_over(Done::Unpacked(unpack(order))),
        }
    }
}
