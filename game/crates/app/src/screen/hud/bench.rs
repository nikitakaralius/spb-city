//! Обвес и обыск: плитки с деталями поверх игры.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

use play::weapon::bench::{BenchView, ICON, Picture, Shown, TILE, TileView, bench_icons, draw_parts};
use play::weapon::icons::{CLOSE, MEDKIT, TAKE_ALL, icon};
use play::weapon::models::GunModels;
use play::weapon::modules::Modules;
use play::weapon::names::{Find, OptionName, Slot, WeaponName};
use play::weapon::offers::{FaceText, ThingId};
use play::weapon::search::{CellKind, CellView, SearchView};
use shared::math::Mat4;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, DARK, Frame, Icon, Ink, KeyLook, Shadow, WHITE, YELLOW};
use crate::screen::hud::label::Label;
use crate::screen::layer::{Face, Place};

static KIT: LazyLock<Icon> = LazyLock::new(|| Icon::parse(MEDKIT));
static BAG: LazyLock<Icon> = LazyLock::new(|| Icon::parse(TAKE_ALL));
static CROSS: LazyLock<Icon> = LazyLock::new(|| Icon::parse(CLOSE));

const TITLE: f64 = 12.5;
const DASH: [f64; 2] = [4.0, 3.0];

/// Рисунок детали. Одинаковым считается только тот же самый.
#[derive(Clone, Debug)]
struct Drawn(Rc<Picture>);

impl PartialEq for Drawn {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Drawn {
    /// Грани внутри места. `opacity`: сколько от них остаётся на фоне с яркостью `behind`; `is_dark`: тёмным по белому.
    fn paint(&self, brush: &mut Brush, frame: Frame, [opacity, behind]: [f64; 2], is_dark: bool) {
        let Picture { width, height, faces } = &*self.0;
        let scale = (frame.width / width).min(frame.height / height);
        let canvas = &mut brush.canvas;
        canvas.save();
        canvas.translate(frame.center()[0] - width * scale / 2.0, frame.center()[1] - height * scale / 2.0);
        canvas.scale(scale, scale);
        for face in faces {
            let own = if is_dark { 255.0 - face.tone } else { face.tone };
            let tone = (own * opacity + behind * (1.0 - opacity)).round();
            let color = format!("rgb({tone},{tone},{tone})");
            canvas.set_fill_style(color.as_str());
            canvas.set_stroke_style(color.as_str());
            canvas.begin_path();
            canvas.move_to(face.corners[0][0], face.corners[0][1]);
            canvas.line_to(face.corners[1][0], face.corners[1][1]);
            canvas.line_to(face.corners[2][0], face.corners[2][1]);
            canvas.close_path();
            canvas.fill();
            canvas.stroke();
        }
        canvas.restore();
    }
}

/// Рисунки модулей крестовины; `None`: рисовать нечего, вместо рисунка крестик.
type BenchPictures = HashMap<(Slot, OptionName), Option<Drawn>>;

/// Рисунки деталей: считаются один раз, когда понадобились.
#[derive(Debug, Default)]
pub struct Pictures {
    bench: Option<(WeaponName, BenchPictures)>,
    finds: HashMap<Find, Option<Drawn>>,
}

impl Pictures {
    fn prepare_bench(&mut self, name: WeaponName, models: &GunModels) {
        if self.bench.as_ref().is_none_or(|(own, _)| *own != name) {
            let icons = bench_icons(name, &Modules::default(), &models.parts(name));
            self.bench = Some((name, icons.into_iter().map(|(place, drawn)| (place, drawn.map(|one| Drawn(Rc::new(one))))).collect()));
        }
    }

    fn find(&mut self, find: Find, models: &GunModels) -> Option<Drawn> {
        let draw = || {
            let detail = models.picture(find)?;
            let shown = Shown { mesh: &detail.mesh, tip: None, above: None, is_behind: detail.behind };
            draw_parts(&[shown], ICON).pop()?.map(|one| Drawn(Rc::new(one)))
        };
        self.finds.entry(find).or_insert_with(draw).clone()
    }
}

/// Темнота к краям, чтобы плитки читались.
#[derive(Clone, Copy, PartialEq)]
struct Gloom([f64; 2]);

impl Face for Gloom {
    const RATIO: Option<f64> = Some(0.125);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.0
    }

    fn paint(&self, brush: &mut Brush) {
        let mut image = brush.canvas.image_data();
        let half = [image.width, image.height].map(|side| f64::from(side) / 2.0);
        for (at, dot) in image.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (at % image.width as usize, at / image.width as usize);
            let distance = shared::js::hypot(&[(x as f64 + 0.5) / half[0] - 1.0, (y as f64 + 0.5) / half[1] - 1.0]);
            let part = ((distance - 0.35) / 0.65).clamp(0.0, 1.0);
            *dot = [8, 10, 13, (part * 0.42 * 255.0).round() as u8];
        }
        brush.canvas.put_image_data(&image, 0, 0);
    }
}

#[derive(Clone, PartialEq)]
struct Tile {
    view: TileView,
    picture: Option<Drawn>,
}

fn dashed(brush: &mut Brush, frame: Frame, color: &str) {
    brush.canvas.set_line_dash(&DASH);
    brush.border(frame, 10.0, 1.5, color);
    brush.canvas.set_line_dash(&[]);
}

impl Face for Tile {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [TILE.width, TILE.height]
    }

    fn paint(&self, brush: &mut Brush) {
        let whole = Frame::new(0.0, 0.0, TILE.width, TILE.height);
        let TileView { title, is_missing, is_near, is_fitted, .. } = self.view;
        let (ground, opacity, color) = match (is_missing, is_near) {
            (true, false) => ("rgba(14,16,19,.4)", 0.35, "rgba(255,255,255,.35)"),
            (true, true) => ("rgba(14,16,19,.75)", 0.6, "rgba(255,255,255,.7)"),
            (false, true) => (WHITE, 1.0, DARK),
            (false, false) => ("rgba(14,16,19,.66)", 0.8, if is_fitted { YELLOW } else { WHITE }),
        };
        brush.fill(whole, 10.0, ground);
        let edge = whole.shrunk(0.75);
        if is_missing {
            dashed(brush, edge, if is_near { WHITE } else { "rgba(255,255,255,.25)" });
        } else if is_fitted {
            brush.border(edge, 10.0, 1.5, YELLOW);
        }
        let place = Frame::new(6.0, 6.0, TILE.width - 12.0, TILE.height - 31.0);
        match &self.picture {
            Some(picture) => picture.paint(brush, place, [opacity, 40.0], is_near && !is_missing),
            None => {
                let [x, y] = place.center();
                brush.canvas.set_global_alpha(0.45);
                brush.text("×", x, y, &Ink::new(34.0, 300, if is_near && !is_missing { DARK } else { WHITE }).centered());
                brush.canvas.set_global_alpha(1.0);
            }
        }
        brush.text(title, TILE.width / 2.0, TILE.height - 16.0, &Ink::new(TITLE, 600, color).centered());
    }
}

/// Линия от ряда к детали, растянутая из короткой картинки.
#[derive(Clone, Copy, PartialEq)]
struct Thread;

const THREAD: f64 = 32.0;

impl Face for Thread {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [THREAD, 3.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.75, THREAD, 1.5), 0.0, "rgba(255,255,255,.4)");
    }
}

/// Точка: курсор или конец линии.
#[derive(Clone, Copy, PartialEq)]
struct Dot {
    radius: f64,
    color: &'static str,
    /// Тёмный ободок.
    edge: Option<&'static str>,
}

impl Face for Dot {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        let side = (self.radius + if self.edge.is_some() { 2.0 } else { 0.0 }) * 2.0;
        [side, side]
    }

    fn paint(&self, brush: &mut Brush) {
        let middle = self.size(brush)[0] / 2.0;
        if let Some(edge) = self.edge {
            brush.disc([middle, middle], middle, edge);
        }
        brush.disc([middle, middle], self.radius, self.color);
    }
}

/// Крестовина с модулями. `opacity`: она проявляется и гаснет.
pub fn show_bench(desk: &mut Desk, pictures: &mut Pictures, (name, view): (WeaponName, &BenchView), models: &GunModels, opacity: f64) {
    pictures.prepare_bench(name, models);
    let icons = &pictures.bench.as_ref().expect("только что нарисованы").1;
    let [x, y] = desk.center();
    let at = |[right, down]: [f64; 2], anchor| Place::new(x + right, y + down, anchor).faded(opacity);
    desk.put("bench-gloom", Gloom([desk.width(), desk.height()]), Place::new(0.0, 0.0, [0.0, 0.0]).faded(opacity));
    for (index, row) in view.rows.iter().enumerate() {
        if let Some([from, to]) = row.line {
            let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
            let length = shared::js::hypot(&[dx, dy]);
            let tilt = Mat4::rotation_z(shared::js::atan2(dy, dx)) * Mat4::scaling(length / THREAD, 1.0, 1.0);
            desk.put_one("bench-thread", index, Thread, at(from, [0.0, 0.5]).tilted(tilt));
            desk.put_one("bench-dot", index, Dot { radius: 3.5, color: YELLOW, edge: None }, at(to, [0.5, 0.5]));
        }
    }
    for (index, tile) in view.tiles.iter().enumerate() {
        let place = at([tile.tile.x, tile.tile.y], [0.5, 0.5]).scaled(view.scale);
        let place = if tile.is_idle { place.faded(0.35 * opacity) } else { place };
        let picture = icons.get(&(tile.tile.slot, tile.tile.option)).cloned().flatten();
        desk.put_one("bench-tile", index, Tile { view: tile.clone(), picture }, place);
    }
    for (index, row) in view.rows.iter().enumerate() {
        let heading = Label { text: row.title.to_owned(), ink: Ink::new(13.0, 600, WHITE) };
        desk.put_one("bench-heading", index, heading, at(row.heading, [0.5, 0.5]).faded(0.75 * opacity));
    }
    let bottom = desk.height();
    let title = Label { text: view.title.to_owned(), ink: Ink::new(22.0, 700, WHITE) };
    desk.put("bench-title", title, Place::new(x, bottom - 47.0, [0.5, 1.0]).faded(opacity));
    let good = view.good.iter().map(|text| (format!("+ {text}"), "#7ee2a8"));
    let bad = view.bad.iter().map(|text| (format!("− {text}"), "#ff9a80"));
    let about: Vec<Label> = good.chain(bad).map(|(text, color)| Label { text, ink: Ink::new(15.0, 600, color) }).collect();
    let widths: Vec<f64> = about.iter().map(|label| label.size(desk.ruler())[0]).collect();
    let mut left = x - (widths.iter().sum::<f64>() + 18.0 * (widths.len() as f64 - 1.0)) / 2.0;
    for (index, (label, width)) in about.into_iter().zip(widths).enumerate() {
        desk.put_one("bench-about", index, label, Place::new(left, bottom - 21.0, [0.0, 1.0]).faded(opacity));
        left += width + 18.0;
    }
    desk.put("bench-cursor", Dot { radius: 5.0, color: WHITE, edge: Some("rgba(0,0,0,.45)") }, at(view.pointer, [0.5, 0.5]));
}

/// Карточка рюкзака целиком: она лежит в мире, и её картинка одна.
#[derive(Clone, PartialEq)]
struct BagCard {
    size: [f64; 2],
    cells: Vec<(CellView, Option<Drawn>)>,
    /// Полоса удержания в точках.
    held: u32,
}

/// Ножка от карточки к рюкзаку.
const STEM: f64 = 120.0;

impl BagCard {
    fn paint_cell(&self, brush: &mut Brush, view: &CellView, picture: Option<&Drawn>) {
        let CellView { cell, id, thing, is_near } = view;
        let frame = Frame::new(cell.x, cell.y, cell.size.width, cell.size.height);
        if id.is_some() && thing.is_none() {
            dashed(brush, frame.shrunk(0.75), "rgba(255,255,255,.14)");
            return;
        }
        brush.fill(frame, 10.0, if *is_near { WHITE } else { "rgba(255,255,255,.07)" });
        let color = if *is_near { DARK } else { WHITE };
        let [x, y] = frame.center();
        match cell.kind {
            CellKind::All => {
                brush.clip(frame, 10.0);
                brush.fill(Frame { width: f64::from(self.held), ..frame }, 0.0, YELLOW);
                brush.canvas.restore();
                let look = KeyLook { height: 26.0, ..KeyLook::ACTION };
                let key = brush.key_width("E", &look);
                // ободок: клавишу видно и на жёлтой полосе
                brush.fill(Frame::new(x - 32.5, y - 14.5, key + 3.0, 29.0), 8.5, "rgba(20,23,26,.35)");
                brush.key("E", x - 31.0, y, &look);
                brush.icon(&BAG, [x - 31.0 + key + 12.0, y - 12.0], 24.0, color);
            }
            CellKind::Close => {
                brush.canvas.set_global_alpha(0.7);
                brush.icon(&CROSS, [x - 9.0, y - 9.0], 18.0, color);
                brush.canvas.set_global_alpha(1.0);
            }
            CellKind::Thing(_) => {
                let place = Frame::new(frame.x + 7.0, frame.y + 5.0, frame.width - 14.0, frame.height - 32.0);
                match (id, picture) {
                    (Some(ThingId::Medkit), _) => {
                        let side = place.height - 8.0;
                        brush.icon(&KIT, [x - side / 2.0, place.y + 4.0], side, "#2fc774");
                    }
                    (Some(ThingId::Weapon(name)), _) => {
                        let gun = Icon::parse(icon(*name));
                        let ratio = gun.size[0] / gun.size[1];
                        let height = place.height.min(place.width / ratio);
                        brush.canvas.set_global_alpha(0.85);
                        brush.icon(&gun, [x - height * ratio / 2.0, place.center()[1] - height / 2.0], height, color);
                        brush.canvas.set_global_alpha(1.0);
                    }
                    (_, Some(picture)) => picture.paint(brush, place, [if *is_near { 1.0 } else { 0.85 }, 30.0], *is_near),
                    _ => {}
                }
                if let Some(FaceText { title, note }) = thing.as_ref().map(|thing| thing.offer.face()) {
                    let ink = Ink::new(TITLE, 600, color);
                    let note_ink = Ink { weight: 500, ..ink };
                    let note = if note.is_empty() { note } else { format!(" {note}") };
                    let whole = brush.width_of(title, &ink) + brush.width_of(&note, &note_ink);
                    let middle = frame.bottom() - 15.0;
                    let written = brush.text(title, x - whole / 2.0, middle, &ink);
                    brush.canvas.set_global_alpha(0.6);
                    brush.text(&note, x - whole / 2.0 + written, middle, &note_ink);
                    brush.canvas.set_global_alpha(1.0);
                }
            }
        }
    }
}

impl Face for BagCard {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 14.0, blur: 40.0, strength: 0.35 });

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.size[0], self.size[1] + STEM]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size;
        let card = Frame::new(0.0, 0.0, width, height);
        brush.fill(card, 16.0, "rgba(10,12,15,.8)");
        brush.border(card.shrunk(0.5), 16.0, 1.0, "rgba(255,255,255,.1)");
        let mut stem = brush.canvas.create_linear_gradient(0.0, height, 0.0, height + STEM);
        stem.add_color_stop(0.0, "#ff8a3c");
        stem.add_color_stop(1.0, "rgba(255,138,60,0)");
        brush.canvas.set_fill_style(&stem);
        brush.canvas.fill_rect(width / 2.0, height, 2.0, STEM);
        for (view, picture) in &self.cells {
            self.paint_cell(brush, view, picture.as_ref());
        }
    }
}

/// Меню рюкзака. Матрица кладёт его в мир. `opened`: доля открытия, от 0 до 1.
pub fn show_search(desk: &mut Desk, pictures: &mut Pictures, view: &SearchView, models: &GunModels, opened: f64) {
    let mut find = |id: Option<ThingId>| match id {
        Some(ThingId::Module(find)) => pictures.find(find, models),
        _ => None,
    };
    let cells: Vec<_> = view.cells.iter().map(|cell| (cell.clone(), find(cell.id))).collect();
    let all = view.cells.iter().find(|one| one.cell.kind == CellKind::All).map_or(0.0, |one| one.cell.size.width);
    let size = [view.size.width, view.size.height];
    let card = BagCard { size, cells, held: (view.held * all).round() as u32 };
    let world = Mat4 { elements: view.matrix };
    // карточка вырастает от нижнего края
    let scale = 0.7 + 0.3 * opened;
    let grow = Mat4::translation(size[0] / 2.0, size[1] + 40.0 * (1.0 - opened), 0.0)
        * Mat4::scaling(scale, scale, 1.0)
        * Mat4::translation(-size[0] / 2.0, -size[1], 0.0);
    let place = Place::new(0.0, 0.0, [0.0, 0.0]).tilted(world * grow).faded(opened);
    desk.put("search-bag", card, place);
    let cursor = Dot { radius: 6.0, color: YELLOW, edge: Some("rgba(0,0,0,.55)") };
    let shift = Mat4::translation(view.pointer[0] - 8.0, view.pointer[1] - 8.0, 0.0);
    desk.put("search-cursor", cursor, place.tilted(world * grow * shift));
}
