//! То, что видит игра в браузере.

use crate::gpu::{Gpu, Screen};
use serde::Deserialize;
use translate::Shared;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::*;

#[wasm_bindgen]
pub struct Engine {
    instance: Instance,
    adapter: Adapter,
    gpu: Gpu,
    about: String,
}

#[derive(Deserialize)]
struct Value {
    name: String,
    kind: String,
    count: usize,
}

/// Перевод без видеокарты, для фонового потока. values как у share().
#[wasm_bindgen]
pub fn translate_pair(values: &str, vertex: &str, fragment: &str, integers: &str) -> Result<String, JsError> {
    let values: Vec<Value> = read(values)?;
    let shared = Shared::new(values.iter().map(|value| (value.name.as_str(), value.kind.as_str(), value.count)));
    Ok(serde_json::to_string(&translate::translate(vertex, fragment, &shared, &read(integers)?).map_err(failure)?)?)
}

fn failure(error: impl std::fmt::Display) -> JsError {
    JsError::new(&error.to_string())
}

fn read<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, JsError> {
    serde_json::from_str(text).map_err(|error| failure(format!("{error}: {text}")))
}

fn size_of(canvas: &HtmlCanvasElement) -> (u32, u32) {
    (canvas.width().max(1), canvas.height().max(1))
}

fn configure(
    surface: &Surface,
    adapter: &Adapter,
    device: &Device,
    size: (u32, u32),
    alpha_mode: CompositeAlphaMode,
) -> Result<SurfaceConfiguration, JsError> {
    let config = surface.get_default_config(adapter, size.0, size.1).ok_or_else(|| failure("холст не подходит"))?;
    let config = SurfaceConfiguration { alpha_mode, ..config };
    surface.configure(device, &config);
    Ok(config)
}

#[wasm_bindgen]
impl Engine {
    pub async fn create(canvas: HtmlCanvasElement) -> Result<Engine, JsError> {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
        let size = size_of(&canvas);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas))?;
        let options = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await?;
        let wanted = Features::RG11B10UFLOAT_RENDERABLE | Features::TIMESTAMP_QUERY | Features::FLOAT32_FILTERABLE;
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                required_features: adapter.features() & wanted,
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await?;
        device.on_uncaptured_error(std::sync::Arc::new(|error| web_sys::console::error_1(&error.to_string().into())));
        let config = configure(&surface, &adapter, &device, size, CompositeAlphaMode::Opaque)?;
        let info = adapter.get_info();
        let features: Vec<&str> = device.features().iter_names().map(|(name, _)| name).collect();
        let about = format!(
            r#"{{"name":{:?},"features":{features:?},"alignment":{}}}"#,
            format!("{} {} {}", info.name, info.driver, info.driver_info),
            device.limits().min_uniform_buffer_offset_alignment
        );
        Ok(Self { gpu: Gpu::new(device, queue, Screen { surface, config }, Shared::new([])), about, instance, adapter })
    }

    /// Прозрачный холст поверх игры; отдаёт номер, под которым на нём показывают.
    pub fn overlay(&mut self, canvas: HtmlCanvasElement) -> Result<u32, JsError> {
        let size = size_of(&canvas);
        let surface = self.instance.create_surface(SurfaceTarget::Canvas(canvas))?;
        let config = configure(&surface, &self.adapter, &self.gpu.device, size, CompositeAlphaMode::PreMultiplied)?;
        Ok(self.gpu.add_screen(Screen { surface, config }))
    }

    /// Выполняется, когда видеокарта отвалилась сама.
    pub fn lost(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |resolve, _| {
            self.gpu.device.set_device_lost_callback(move |reason, message| {
                if reason != DeviceLostReason::Destroyed {
                    resolve.call1(&JsValue::NULL, &message.into()).ok();
                }
            });
        })
    }

    #[wasm_bindgen(getter)]
    pub fn about(&self) -> String {
        self.about.clone()
    }

    /// values: общие значения игры, `[{name, kind, count}]`; в ответ их места, `[{name, kind, count, offset}]`.
    pub fn share(&mut self, values: &str) -> Result<String, JsError> {
        let values: Vec<Value> = read(values)?;
        self.gpu.share(Shared::new(values.iter().map(|value| (value.name.as_str(), value.kind.as_str(), value.count))));
        Ok(serde_json::to_string(self.gpu.shared().fields())?)
    }

    /// Перевод для program(). integers: целые в памяти атрибуты, `{"aP": "i"}`.
    pub fn translate(&self, vertex: &str, fragment: &str, integers: &str) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.gpu.translate(vertex, fragment, &read(integers)?).map_err(failure)?)?)
    }

    /// translated: готовый перевод; is_soft: прозрачность решает, сколько точек сглаживания закрыть.
    pub fn program(&mut self, translated: &str, is_soft: bool) -> Result<u32, JsError> {
        Ok(self.gpu.program(read(translated)?, is_soft))
    }

    pub fn pipeline(&mut self, state: &str) -> Result<u32, JsError> {
        Ok(self.gpu.pipeline(&read(state)?))
    }

    pub fn free_pipeline(&mut self, id: u32) {
        self.gpu.free_pipeline(id);
    }

    pub fn buffer(&mut self, size: u32, is_index: bool) -> u32 {
        self.gpu.buffer(size, is_index)
    }

    pub fn write_buffer(&self, id: u32, offset: u32, data: &[u8]) {
        self.gpu.write_buffer(id, offset, data);
    }

    pub fn free_buffer(&mut self, id: u32) {
        self.gpu.free_buffer(id);
    }

    pub fn image(&mut self, shape: &str) -> Result<u32, JsError> {
        Ok(self.gpu.image(&read(shape)?))
    }

    pub fn write_image(&self, id: u32, layer: u32, mip: u32, data: &[u8]) {
        self.gpu.write_image(id, layer, mip, data);
    }

    pub fn free_image(&mut self, id: u32) {
        self.gpu.free_image(id);
    }

    pub fn sampler(&mut self, sampling: &str) -> Result<u32, JsError> {
        Ok(self.gpu.sampler(&read(sampling)?))
    }

    pub fn bindings(&mut self, program: u32, classes: &str, textures: &[u32], samplers: &[u32]) -> u32 {
        self.gpu.bindings(program, classes, textures, samplers)
    }

    pub fn resize(&mut self, screen: u32, width: u32, height: u32) {
        self.gpu.resize(screen, width, height);
    }

    pub fn run(&mut self, commands: &[u32], numbers: &[u8], turn: u32, is_timed: bool) {
        self.gpu.run(commands, numbers, turn, is_timed);
    }

    /// Пришедшие ответы тройками: номер отправки, миллисекунды, видно ли.
    pub fn answers(&self) -> Vec<f64> {
        self.gpu.answers().concat()
    }

    /// Обещание: видеокарта закончила всё, что ей отправили.
    pub fn finished(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |resolve, _| {
            let resolve = Signal(resolve);
            self.gpu.queue.on_submitted_work_done(move || resolve.send());
        })
    }
}

/// В браузере один поток, поэтому функцию страницы можно отдать обработчику.
struct Signal(js_sys::Function);

unsafe impl Send for Signal {}

impl Signal {
    fn send(&self) {
        let _ = self.0.call0(&JsValue::NULL);
    }
}
