//! Обыск рюкзака: над ним прямо в городе висит чёрное меню с вещами. Мышь водит курсор по меню, а не поворачивает взгляд.

mod layout;
mod plane;

use shared::js::{self, atan2, clamp, cos, sin};
use shared::math::{Vec3, wrap_angle};
use shared::motion::approach;

pub use layout::{CellKind, Layout, MenuCell, cell_at, lay_out_menu, menu_scale};
pub use plane::{Plane, matrix_of};

use super::catalog::v;
use super::city::Moment;
use super::offers::{Thing, ThingId};
use super::projection::Size;
use crate::shots::{Trace, trace};

const NEAREST: f64 = 1.35;
const FARTHEST: f64 = 1.7;
const TIGHTEST: f64 = 0.6;
const WALL_GAP: f64 = 0.3;
/// Насколько середина меню ниже глаз, в долях расстояния, и насколько оно повёрнуто боком.
const BELOW: f64 = 0.1;
const TILT: f64 = 0.16;
/// На узком экране внизу кнопки, там меню выше глаз.
const BELOW_NARROW: f64 = -0.1;
const LEFT: f64 = 3.6;
const TURNED_AWAY: f64 = 1.25;
const STEER: f64 = 11.0;
const MARGIN: f64 = 30.0;

/// Что выбрано в меню: вещь, всё сразу или выход.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Thing(Thing),
    All,
    Close,
}

/// Открытое меню.
#[derive(Clone, Debug)]
pub struct Menu {
    /// Номер рюкзака или ящика, в котором роются, и его место.
    pub store: u32,
    place: [f64; 2],
    pub layout: Layout,
    plane: Plane,
    middle: Vec3,
    things: Vec<Thing>,
    order: Vec<ThingId>,
    pointer: [f64; 2],
    steer: [f64; 2],
    held: f64,
}

/// Плитка, какой её рисовать.
#[derive(Clone, Debug, PartialEq)]
pub struct CellView {
    pub cell: MenuCell,
    /// Вещь, которая тут лежала с открытия меню.
    pub id: Option<ThingId>,
    /// Она же, если её ещё не забрали.
    pub thing: Option<Thing>,
    pub is_near: bool,
}

/// Меню целиком.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchView {
    pub size: Size,
    pub cells: Vec<CellView>,
    pub pointer: [f64; 2],
    /// Какая доля удержания клавиши прошла.
    pub held: f64,
    /// Место меню на экране.
    pub matrix: [f64; 16],
}

#[derive(Clone, Debug, Default)]
pub struct Search(Option<Menu>);

const fn is_narrow(Size { width, height }: Size) -> bool {
    width < height
}

fn lay(things: &[Thing], screen: Size) -> (Vec<ThingId>, Layout) {
    let order: Vec<ThingId> = things.iter().map(|thing| thing.id).collect();
    let guns = order.iter().filter(|id| matches!(id, ThingId::Weapon(_))).count();
    let layout = lay_out_menu(guns, order.len() - guns, is_narrow(screen));
    (order, layout)
}

/// Меню стоит там, где рюкзак, но не вплотную к глазам и не внутри дома. Отдаёт плоскость, её середину и куда довернуть взгляд.
fn stand(moment: &Moment, [x, y]: [f64; 2], menu: Size) -> (Plane, Vec3, [f64; 2]) {
    let (look, sight) = (moment.player.look, moment.sight);
    let below = if is_narrow(sight.screen) { BELOW_NARROW } else { BELOW };
    let (dx, dy) = (x - look.x, y - look.y);
    let gap = js::hypot(&[dx, dy]);
    let yaw = if gap > 0.5 { atan2(dx, dy) } else { look.yaw };
    let ahead = v(sin(yaw), 0.0, -cos(yaw));
    let eye = sight.eye();
    let room = trace(moment.city, eye, ahead, Trace { range: 3.0, sees_people: false, start: 0.0 }).distance;
    let away = js::max(TIGHTEST, js::min(clamp(gap, NEAREST, FARTHEST), room - WALL_GAP));
    let metres = (menu_scale(menu, sight.screen) * away * 2.0) / (sight.zoom() * sight.screen.height);
    let middle = v(eye.x + ahead.x * away, eye.y + ahead.y * away - below * away, eye.z + ahead.z * away);
    let right = v(cos(yaw + TILT) * metres, 0.0, sin(yaw + TILT) * metres);
    let down = v(0.0, -metres, 0.0);
    let corner = middle - (right * menu.width + down * menu.height) / 2.0;
    (Plane { corner, right, down }, middle, [wrap_angle(yaw - look.yaw), -js::atan(BELOW) - look.pitch])
}

impl Menu {
    fn is_offered(&self, cell: &MenuCell) -> bool {
        match cell.kind {
            CellKind::Thing(index) => self.things.iter().any(|thing| thing.id == self.order[index]),
            CellKind::All | CellKind::Close => true,
        }
    }

    fn near(&self) -> Option<&MenuCell> {
        cell_at(&self.layout, self.pointer).filter(|cell| self.is_offered(cell))
    }

    fn is_turned_away(&self, moment: &Moment) -> bool {
        let Vec3 { x, y, z } = moment.sight.camera.to_camera(self.middle - moment.sight.eye());
        z > -0.1 || (js::hypot(&self.steer) < 0.1 && js::hypot(&[x, y]) / -z > TURNED_AWAY)
    }
}

impl Search {
    /// Номер рюкзака или ящика, в котором роются.
    pub fn store(&self) -> Option<u32> {
        self.0.as_ref().map(|menu| menu.store)
    }

    pub const fn is_open(&self) -> bool {
        self.0.is_some()
    }

    pub fn close(&mut self) {
        self.0 = None;
    }

    pub fn choice(&self) -> Option<Choice> {
        let menu = self.0.as_ref()?;
        match menu.near()?.kind {
            CellKind::Thing(index) => menu.things.iter().find(|thing| thing.id == menu.order[index]).cloned().map(Choice::Thing),
            CellKind::All => Some(Choice::All),
            CellKind::Close => Some(Choice::Close),
        }
    }

    /// Курсор сразу стоит на первой вещи.
    pub fn open(&mut self, moment: &Moment, store: u32, place: [f64; 2], things: Vec<Thing>) {
        let (order, layout) = lay(&things, moment.sight.screen);
        let (plane, middle, steer) = stand(moment, place, layout.size);
        let first = layout.cells[0];
        let pointer = [first.x + first.size.width / 2.0, first.y + first.size.height / 2.0];
        self.0 = Some(Menu { store, place, layout, plane, middle, things, order, pointer, steer, held: 0.0 });
    }

    /// Мышь сдвинули.
    pub fn move_pointer(&mut self, [right, down]: [f64; 2]) {
        if let Some(menu) = &mut self.0 {
            let Size { width, height } = menu.layout.size;
            menu.pointer =
                [clamp(menu.pointer[0] + right, -MARGIN, width + MARGIN), clamp(menu.pointer[1] + down, -MARGIN, height + MARGIN)];
        }
    }

    /// Плитки коснулись пальцем, место в точках меню. Отвечает, можно ли её выбрать.
    pub fn touch(&mut self, at: [f64; 2]) -> bool {
        let Some(menu) = &mut self.0 else { return false };
        let inside =
            |cell: &&MenuCell| (0.0..=cell.size.width).contains(&(at[0] - cell.x)) && (0.0..=cell.size.height).contains(&(at[1] - cell.y));
        let Some(&cell) = menu.layout.cells.iter().find(inside) else { return false };
        menu.pointer = [cell.x + cell.size.width / 2.0, cell.y + cell.size.height / 2.0];
        menu.is_offered(&cell)
    }

    /// `things`: что ещё лежит, `held`: какая доля удержания клавиши прошла. Взгляд сам подходит к меню.
    pub fn step(&mut self, moment: &mut Moment, things: Vec<Thing>, dt: f64, held: f64) {
        let Some(menu) = &mut self.0 else { return };
        menu.things = things;
        menu.held = held;
        let [x, y] = moment.place();
        let walked = js::hypot(&[menu.place[0] - x, menu.place[1] - y]) > LEFT;
        if menu.things.is_empty() || walked || menu.is_turned_away(moment) {
            return self.close();
        }
        // Плитки остаются на местах, пока не появится новая вещь: под курсором ничего не прыгает.
        if menu.things.iter().any(|thing| !menu.order.contains(&thing.id)) {
            (menu.order, menu.layout) = lay(&menu.things, moment.sight.screen);
            (menu.plane, menu.middle, menu.steer) = stand(moment, menu.place, menu.layout.size);
        }
        let share = approach(dt, STEER);
        let [yaw, pitch] = menu.steer.map(|value| value * share);
        menu.steer = [menu.steer[0] - yaw, menu.steer[1] - pitch];
        moment.player.look.yaw += yaw;
        moment.player.look.pitch += pitch;
    }

    /// Камера должна уже стоять на месте кадра.
    pub fn view(&self, sight: &super::city::Sight) -> Option<SearchView> {
        let menu = self.0.as_ref()?;
        let near = menu.near();
        let cells = menu.layout.cells.iter().map(|cell| {
            let id = if let CellKind::Thing(index) = cell.kind { Some(menu.order[index]) } else { None };
            let thing = id.and_then(|id| menu.things.iter().find(|thing| thing.id == id)).cloned();
            CellView { cell: *cell, id, thing, is_near: near == Some(cell) }
        });
        Some(SearchView {
            size: menu.layout.size,
            cells: cells.collect(),
            pointer: menu.pointer,
            held: menu.held,
            matrix: matrix_of(&sight.camera, &menu.plane, sight.screen),
        })
    }
}
