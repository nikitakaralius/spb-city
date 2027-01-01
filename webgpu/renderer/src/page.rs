//! То, что видит страница в браузере.

use crate::city::City;
use crate::renderer::{Counts, Renderer, Shot, Work};
use crate::signal::signal;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::*;

#[wasm_bindgen]
pub struct Probe {
    renderer: Renderer,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    about: String,
}

fn failure(error: impl std::fmt::Display) -> JsError {
    JsError::new(&error.to_string())
}

fn list(counts: Counts) -> Vec<u32> {
    vec![counts.draws, counts.triangles, counts.shadow_triangles]
}

#[wasm_bindgen]
impl Probe {
    pub async fn create(canvas: HtmlCanvasElement, city: Vec<u8>, materials: &str) -> Result<Probe, JsError> {
        let size = (canvas.width(), canvas.height());
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas))?;
        let options = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await?;
        let wanted = Features::RG11B10UFLOAT_RENDERABLE | Features::TIMESTAMP_QUERY | Features::INDIRECT_FIRST_INSTANCE;
        let limits = Limits { max_buffer_size: adapter.limits().max_buffer_size, ..Limits::default() };
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                required_features: adapter.features() & wanted,
                required_limits: limits,
                ..Default::default()
            })
            .await?;
        device.on_uncaptured_error(std::sync::Arc::new(|error| web_sys::console::error_1(&error.to_string().into())));
        let config = surface.get_default_config(&adapter, size.0, size.1).ok_or_else(|| failure("холст не подходит"))?;
        surface.configure(&device, &config);
        let info = adapter.get_info();
        let about = format!("{} {} {}", info.name, info.driver, info.driver_info);
        let sources = serde_json::from_str(materials)?;
        let city = City::read(city).map_err(failure)?;
        let renderer = Renderer::new(device, queue, city, &sources, config.format, size);
        Ok(Self { renderer, surface, config, about })
    }

    #[wasm_bindgen(getter)]
    pub fn about(&self) -> String {
        self.about.clone()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&self.renderer.device, &self.config);
        self.renderer.resize(width, height);
    }

    /// Сколько треугольников осталось после отсечения в последнем кадре.
    pub async fn survivors(&self) -> u32 {
        self.renderer.survivors().await
    }

    /// Отсекать ли невидимое на видеокарте.
    pub fn cull(&mut self, is_on: bool) {
        self.renderer.is_culling = is_on;
    }

    /// Рисует кадр, возвращает вызовы, треугольники сцены и треугольники теней.
    pub fn draw(&mut self, x: f64, y: f64, height: f32, yaw: f32, pitch: f32) -> Vec<u32> {
        let (CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame)) = self.surface.get_current_texture() else {
            return Vec::new();
        };
        let screen = frame.texture.create_view(&Default::default());
        let counts = self.renderer.render(&Shot { x, y, height, yaw, pitch }, Some(&screen), Work::Frame);
        self.renderer.queue.present(frame);
        list(counts)
    }

    /// Рисует одну и ту же часть кадра много раз подряд, не показывая. `part`: scene или shadows.
    #[expect(clippy::too_many_arguments, reason = "из браузера структуру не передать")]
    pub fn repeat(&mut self, x: f64, y: f64, height: f32, yaw: f32, pitch: f32, part: &str, times: u32) -> Vec<u32> {
        let work = if part == "scene" { Work::Scene } else { Work::Shadows };
        let counts = (0..times).map(|_| self.renderer.render(&Shot { x, y, height, yaw, pitch }, None, work)).last();
        list(counts.unwrap_or_default())
    }

    /// Включает погоду: day, sunset, rain или snow.
    pub fn mood(&mut self, name: &str) -> Result<(), JsError> {
        if self.renderer.set_mood(name) { Ok(()) } else { Err(failure(format!("нет погоды {name}"))) }
    }

    /// Двигает время: от него идут дождь, снег и рябь.
    pub fn advance(&mut self, seconds: f32) {
        self.renderer.advance(seconds);
    }

    /// Какие кварталы есть в файле: t и номер, у подробных d и номер.
    pub fn tiles(&self) -> Vec<String> {
        self.renderer.tiles()
    }

    /// Ждёт, пока видеокарта закончит всё отправленное.
    pub async fn finish(&self) {
        let (send, done) = signal();
        self.renderer.queue.on_submitted_work_done(move || send(()));
        done.await;
    }
}
