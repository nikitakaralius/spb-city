use crate::platform::Threads;
use city::props::FACADE_ATLAS_HEIGHT;
use gpu::scene::{PixelFormat, Pixels, Sampling, Texture};
use render::scene::Scene;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use world::office::{Done, Errand, Office};
use world::props::greenery::Greenery;

const FACADE_ATLAS_WIDTH: u32 = 1024;

/// Рисунки фасадов и листвы: их рисуют в фоне.
pub(super) struct Paint {
    pictures: Receiver<Option<Done>>,
    left: usize,
}

impl Paint {
    /// leaves: сторона картинки листвы.
    pub fn start(office: &Arc<Office>, threads: &Rc<dyn Threads>, leaves: u32) -> Self {
        let (sender, pictures) = channel();
        threads.run(office, Errand::Facades, sender.clone());
        threads.run(office, Errand::Leaves(leaves), sender);
        Self { pictures, left: 2 }
    }

    pub fn is_drawing(&self) -> bool {
        self.left > 0
    }

    pub fn take(&mut self, scene: &mut Scene, greenery: &mut Greenery) {
        for picture in self.pictures.try_iter() {
            self.left -= 1;
            match picture {
                Some(Done::Facades(pixels)) => {
                    let texture = Texture::new(FACADE_ATLAS_WIDTH, FACADE_ATLAS_HEIGHT as u32, PixelFormat::Rgba8, Pixels::Bytes(pixels))
                        .with_sampling(Sampling::SMOOTH)
                        .with_mips()
                        .freed_after_upload();
                    scene.shared.facades.set(Some(scene.store.add_texture(texture)));
                }
                Some(Done::Leaves(side, pixels)) => greenery.set_leaves(scene, side, pixels),
                // не нарисовалось: дома останутся гладкими, игра пойдёт дальше
                _ => {}
            }
        }
    }
}
