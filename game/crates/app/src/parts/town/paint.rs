use crate::platform::Threads;
use canvas::Studio;
use city::props::{FACADE_ATLAS_HEIGHT, build_facade_atlas, build_foliage_atlas};
use gpu::scene::{PixelFormat, Pixels, Sampling, Texture};
use render::scene::Scene;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};
use world::props::greenery::Greenery;

const FACADE_ATLAS_WIDTH: u32 = 1024;

enum Painted {
    Facades(Vec<u8>),
    Leaves(u32, Vec<u8>),
}

/// Рисунки фасадов и листвы: их рисуют в фоне.
pub(super) struct Paint {
    pictures: Receiver<Painted>,
    left: usize,
}

impl Paint {
    /// leaves: сторона картинки листвы.
    pub fn start(studio: &Studio, threads: &Rc<dyn Threads>, leaves: u32) -> Self {
        let (sender, pictures) = channel();
        let (facade_sender, facade_studio, studio) = (sender.clone(), studio.clone(), studio.clone());
        // если игру закрыли, картинка уже никому не нужна
        threads.run(Box::new(move || _ = facade_sender.send(Painted::Facades(build_facade_atlas(&facade_studio)))));
        threads.run(Box::new(move || _ = sender.send(Painted::Leaves(leaves, build_foliage_atlas(&studio, leaves)))));
        Self { pictures, left: 2 }
    }

    pub fn is_drawing(&self) -> bool {
        self.left > 0
    }

    pub fn take(&mut self, scene: &mut Scene, greenery: &mut Greenery) {
        for picture in self.pictures.try_iter() {
            self.left -= 1;
            match picture {
                Painted::Facades(pixels) => {
                    let texture = Texture::new(FACADE_ATLAS_WIDTH, FACADE_ATLAS_HEIGHT as u32, PixelFormat::Rgba8, Pixels::Bytes(pixels))
                        .with_sampling(Sampling::SMOOTH)
                        .with_mips()
                        .freed_after_upload();
                    scene.shared.facades.set(Some(scene.store.add_texture(texture)));
                }
                Painted::Leaves(side, pixels) => greenery.set_leaves(scene, side, pixels),
            }
        }
    }
}
