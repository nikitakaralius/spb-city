use js_sys::ArrayBuffer;
use wasm_bindgen::prelude::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{AudioBuffer, BaseAudioContext, Response, console};

use super::{Held, Pending, Shelf};
use crate::graph::{Buffer, Context};

/// Скачивает записи из папки сайта. Одну и ту же, пока она кому-то нужна, держит в одном экземпляре.
pub struct Library {
    folder: String,
    context: BaseAudioContext,
    clips: Held,
}

impl Library {
    /// Папка со слешем на конце, в игре `sounds/`.
    pub fn new(context: &Context, folder: &str) -> Self {
        Self { folder: folder.to_owned(), context: context.base().clone(), clips: Held::default() }
    }

    fn load<Value: 'static>(
        &self,
        pending: &Pending<Value>,
        file: &str,
        open: impl AsyncFnOnce(Response) -> Result<Value, JsValue> + 'static,
    ) {
        let (path, answer) = (format!("{}{file}", self.folder), pending.clone());
        spawn_local(async move {
            let loaded = match fetch(&path).await {
                Ok(response) => open(response).await,
                Err(error) => Err(error),
            };
            answer.settle(loaded.inspect_err(|error| console::warn_2(&format!("Звук {path}:").into(), error)).ok());
        });
    }
}

async fn fetch(path: &str) -> Result<Response, JsValue> {
    let window = web_sys::window().ok_or("нет окна")?;
    let response: Response = JsFuture::from(window.fetch_with_str(path)).await?.dyn_into()?;
    if response.ok() { Ok(response) } else { Err(response.status().into()) }
}

impl Shelf for Library {
    fn clip(&self, name: &str) -> Pending<Buffer> {
        if let Some(held) = self.clips.get(name) {
            return held;
        }
        let pending = Pending::default();
        let (title, context) = (name.to_owned(), self.context.clone());
        self.load(&pending, &format!("{name}.m4a"), async move |response: Response| {
            let file: ArrayBuffer = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
            let samples: AudioBuffer = JsFuture::from(context.decode_audio_data(&file)?).await?.dyn_into()?;
            Ok(Buffer::new(&title, samples))
        });
        self.clips.keep(name, &pending);
        pending
    }

    fn text(&self, file: &str) -> Pending<String> {
        let pending = Pending::default();
        self.load(&pending, file, async |response: Response| {
            JsFuture::from(response.text()?).await?.as_string().ok_or_else(|| "не текст".into())
        });
        pending
    }
}
