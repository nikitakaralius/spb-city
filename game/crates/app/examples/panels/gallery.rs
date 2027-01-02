//! Снимает панели без окна: тот же рендер и тот же слой, что в игре, только вместо города ровный фон.

use std::path::PathBuf;

use app::screen::desk::Desk;
use app::screen::draw::{Brush, Frame};
use app::screen::layer::{Face, Layer, Place};
use canvas::{ImageData, Studio};
use gpu::draw::Renderer;
use gpu::scene::{Store, Uniforms};
use shared::math::Color;

/// Небо и мостовая: на них видно, хватает ли тени.
#[derive(PartialEq)]
struct Backdrop([f64; 2]);

impl Face for Backdrop {
    const RATIO: Option<f64> = Some(0.5);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.0
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.0;
        for (from, to, top, bottom) in [(0.0, 0.5, "#8fb3d4", "#dfe6ea"), (0.5, 1.0, "#8d8a84", "#55534f")] {
            let mut shade = brush.canvas.create_linear_gradient(0.0, from * height, 0.0, to * height);
            shade.add_color_stop(0.0, top);
            shade.add_color_stop(1.0, bottom);
            brush.canvas.set_fill_style(&shade);
            brush.canvas.fill_rect(0.0, from * height, width, (to - from) * height);
        }
        brush.fill(Frame::new(width * 0.1, height * 0.2, width * 0.3, height * 0.35), 0.0, "#c9a45c");
    }
}

pub struct Gallery {
    pub layer: Layer,
    pub store: Store,
    renderer: Renderer,
    folder: PathBuf,
    studio: Studio,
}

impl Gallery {
    pub fn open(folder: PathBuf) -> Self {
        let renderer = pollster::block_on(Renderer::headless(8, 8, &Uniforms::new())).expect("видеокарта есть");
        let studio = Studio::new();
        let mut store = Store::new();
        let layer = Layer::new(&mut store, studio.clone());
        std::fs::create_dir_all(&folder).expect("папка для снимков создаётся");
        Self { layer, store, renderer, folder, studio }
    }

    /// Раскладывает панели, рисует кадр и пишет его в файл.
    pub fn shoot(&mut self, name: &str, size: [f64; 2], ratio: f64, now: f64, mut lay: impl FnMut(&mut Desk)) {
        let dots = size.map(|side| (side * ratio) as u32);
        self.renderer.set_size(dots[0], dots[1]);
        self.renderer.set_window_size(dots[0], dots[1]);
        // шейдеры собираются в первом кадре, а видны во втором
        for _ in 0..2 {
            self.layer.begin(&mut self.store, size, ratio);
            let mut desk = Desk { layer: &mut self.layer, store: &mut self.store, now };
            desk.put("backdrop", Backdrop(size), Place::new(0.0, 0.0, [0.0, 0.0]));
            lay(&mut desk);
            self.renderer.set_clear_color(Color::new(0.5, 0.5, 0.5), 1.0);
            self.renderer.clear();
            self.layer.render(&mut self.renderer, &mut self.store, None);
            self.renderer.wait_pipelines();
            self.layer.spoil();
        }
        let frame = self.renderer.read_frame().expect("рисуем без окна");
        assert_eq!(self.renderer.take_errors(), Vec::<String>::new());
        let mut bytes = frame.bytes;
        if format!("{:?}", frame.format).starts_with("Bgra") {
            bytes.as_chunks_mut::<4>().0.iter_mut().for_each(|dot| dot.swap(0, 2));
        }
        let mut picture = self.studio.canvas(frame.width, frame.height);
        picture.put_image_data(&ImageData { width: frame.width, height: frame.height, data: bytes }, 0, 0);
        let path = self.folder.join(format!("{name}.png"));
        std::fs::write(&path, picture.to_png().expect("снимок кодируется")).expect("снимок пишется");
        println!("{} (перерисовано панелей: {})", path.display(), self.layer.painted);
    }
}
