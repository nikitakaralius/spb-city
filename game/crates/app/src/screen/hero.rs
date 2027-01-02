//! Картинка, за которой собирается город.

use canvas::{Canvas, ImageData};
use image_webp::WebPDecoder;
use std::io::Cursor;
use std::rc::Rc;

use super::desk::{Desk, progress};
use super::draw::Brush;
use super::layer::{Face, Place};
use crate::platform::{FileAnswer, Files};
use shared::js::max;

/// У́же этого картинка нужна стоячая.
const TALL_RATIO: f64 = 0.8;
/// Картинка медленно приближается, мс.
const ZOOM_TIME: f64 = 50_000.0;
const ZOOM: f64 = 0.13;
const FADE: f64 = 900.0;

/// В программе картинки лежат внутри неё.
#[cfg(not(target_arch = "wasm32"))]
fn bytes_of(_: &dyn Files, is_tall: bool) -> FileAnswer {
    const WIDE: &[u8] = include_bytes!("../../../../../client/page/hero-22073f62.webp");
    const TALL: &[u8] = include_bytes!("../../../../../client/page/hero-p-43266833.webp");
    FileAnswer::Ready(if is_tall { TALL } else { WIDE }.into())
}

/// Страница показывает те же картинки при загрузке: они уже у браузера.
#[cfg(target_arch = "wasm32")]
pub fn bytes_of(files: &dyn Files, is_tall: bool) -> FileAnswer {
    files.read(if is_tall { "hero-tall.webp" } else { "hero-wide.webp" })
}

pub fn is_tall(width: f64, height: f64) -> bool {
    width / height <= TALL_RATIO
}

#[derive(Clone)]
struct Picture {
    page: [f64; 2],
    is_tall: bool,
    drawn: Rc<Canvas>,
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        (self.page, self.is_tall) == (other.page, other.is_tall)
    }
}

fn decode(bytes: &[u8]) -> ImageData {
    let mut decoder = WebPDecoder::new(Cursor::new(bytes)).expect("картинка собрана вместе с игрой");
    let (width, height) = decoder.dimensions();
    let mut read = vec![0; decoder.output_buffer_size().expect("картинка не огромная")];
    decoder.read_image(&mut read).expect("картинка целая");
    let data = if decoder.has_alpha() {
        read
    } else {
        read.as_chunks::<3>().0.iter().flat_map(|&[red, green, blue]| [red, green, blue, 255]).collect()
    };
    ImageData { width, height, data }
}

impl Face for Picture {
    const RATIO: Option<f64> = Some(1.0);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.page
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.page;
        let [own_width, own_height] = [self.drawn.width(), self.drawn.height()].map(f64::from);
        let scale = max(width / own_width, height / own_height);
        let [shown_width, shown_height] = [own_width * scale, own_height * scale];
        brush.canvas.draw_image_scaled(&self.drawn, (width - shown_width) / 2.0, (height - shown_height) / 2.0, shown_width, shown_height);
    }
}

/// Картинка во весь экран: стоит, пока город закрыт, и тает, когда его открыли.
#[derive(Default)]
pub struct Hero {
    /// Разобранная картинка и стоячая ли она.
    drawn: Option<(Rc<Canvas>, bool)>,
    opened_at: Option<f64>,
    is_gone: bool,
}

impl Hero {
    /// Город снимают или меряют: картинка ни к чему.
    pub const fn gone() -> Self {
        Self { drawn: None, opened_at: None, is_gone: true }
    }

    pub fn show(&mut self, desk: &mut Desk, files: &dyn Files, is_veiled: bool) {
        if self.is_gone {
            return;
        }
        let gone = if is_veiled { 0.0 } else { progress(desk.now, *self.opened_at.get_or_insert(desk.now), FADE) };
        if gone >= 1.0 {
            (self.is_gone, self.drawn) = (true, None);
            return;
        }
        let left = 1.0 - progress(desk.now, 0.0, ZOOM_TIME);
        let [x, y] = desk.center();
        let page = [desk.width(), desk.height()];
        let is_tall = is_tall(page[0], page[1]);
        if self.drawn.as_ref().is_none_or(|(_, was_tall)| *was_tall != is_tall) {
            let FileAnswer::Ready(bytes) = bytes_of(files, is_tall) else { return };
            let image = decode(&bytes);
            let mut whole = desk.layer.studio().canvas(image.width, image.height);
            whole.put_image_data(&image, 0, 0);
            self.drawn = Some((Rc::new(whole), is_tall));
        }
        let drawn = Rc::clone(&self.drawn.as_ref().expect("только что разобрана").0);
        let picture = Picture { page, is_tall, drawn };
        desk.put("hero", picture, Place::new(x, y, [0.5, 0.5]).scaled(1.0 + ZOOM * (1.0 - left * left)).faded(1.0 - gone));
    }
}
