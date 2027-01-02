//! Модели оружия: файлы приезжают по одному, собираются по одной за кадр.

use crate::platform::{FileAnswer, Files};
use play::weapon::models::{GunAssembly, GunModels};
use std::rc::Rc;

struct Delivery {
    assembly: GunAssembly,
    /// чего ещё ждём
    waiting: Vec<&'static str>,
}

/// Модели, которые сами приезжают и собираются.
pub struct Rack {
    delivery: Option<Box<Delivery>>,
    models: Option<Rc<GunModels>>,
}

impl Default for Rack {
    fn default() -> Self {
        let assembly = GunAssembly::default();
        let waiting = assembly.files();
        Self { delivery: Some(Box::new(Delivery { assembly, waiting })), models: None }
    }
}

impl Delivery {
    /// Файл приехал целиком: разбирает его. Ошибка: моделей не будет.
    fn step(&mut self, files: &dyn Files) -> Result<Option<GunModels>, String> {
        let mut failure = None;
        self.waiting.retain(|file| match files.read(&format!("models/{file}.glb")) {
            FileAnswer::Waiting => true,
            FileAnswer::Ready(bytes) => {
                failure = failure.take().or_else(|| self.assembly.add(file, &bytes).err().map(|error| error.to_string()));
                false
            }
            FileAnswer::Failed(why) => {
                failure = Some(why);
                false
            }
        });
        match failure {
            Some(failure) => Err(failure),
            None if self.waiting.is_empty() => self.assembly.step().map_err(|error| error.to_string()),
            None => Ok(None),
        }
    }
}

impl Rack {
    pub const fn models(&self) -> Option<&Rc<GunModels>> {
        self.models.as_ref()
    }

    /// Модели ещё едут или собираются.
    pub const fn is_waiting(&self) -> bool {
        self.delivery.is_some()
    }

    pub fn step(&mut self, files: &dyn Files) -> Result<(), String> {
        let Some(delivery) = &mut self.delivery else { return Ok(()) };
        let answer = delivery.step(files);
        if !matches!(answer, Ok(None)) {
            self.delivery = None;
        }
        self.models = answer?.map(Rc::new);
        Ok(())
    }
}
