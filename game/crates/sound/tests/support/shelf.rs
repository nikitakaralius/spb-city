use std::cell::RefCell;
use std::path::PathBuf;

use sound::files::{Folder, Library, Pending, Shelf};
use sound::graph::{Buffer, Context};

/// Настоящие записи, но приходят они только между шагами.
pub struct StepShelf {
    library: Library,
    clips: RefCell<Vec<Pending<Buffer>>>,
    texts: RefCell<Vec<Pending<String>>>,
}

impl StepShelf {
    pub fn new(context: &Context) -> Self {
        let sounds = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../client/sounds");
        Self { library: Library::new(context, Folder(sounds)), clips: RefCell::default(), texts: RefCell::default() }
    }

    pub fn settle(&self) {
        for clip in self.clips.take() {
            clip.wait();
        }
        for text in self.texts.take() {
            text.wait();
        }
    }
}

impl Shelf for StepShelf {
    fn clip(&self, name: &str) -> Pending<Buffer> {
        let clip = self.library.clip(name);
        self.clips.borrow_mut().push(clip.clone());
        clip
    }

    fn text(&self, file: &str) -> Pending<String> {
        let text = self.library.text(file);
        self.texts.borrow_mut().push(text.clone());
        text
    }
}
