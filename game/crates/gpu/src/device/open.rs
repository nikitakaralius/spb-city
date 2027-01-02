use super::{Image, ImageShape, Trash};
use std::sync::{Arc, Mutex};
use wgpu::*;

/// Почему видеокарта не открылась.
#[derive(Debug)]
pub struct OpenError(String);

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for OpenError {}

fn failure(error: impl std::fmt::Display) -> OpenError {
    OpenError(error.to_string())
}

/// Куда показывают готовый кадр.
pub enum Window {
    /// окно программы или холст страницы
    Surface { surface: Surface<'static>, config: SurfaceConfiguration },
    /// без окна: картинка, которую можно прочитать
    Hidden(Image),
}

impl Window {
    pub fn hidden(device: &Device, width: u32, height: u32, trash: Trash) -> Self {
        let shape = ImageShape {
            width,
            height,
            layers: 1,
            mips: 1,
            samples: 1,
            format: TextureFormat::Rgba8Unorm,
            view: TextureViewDimension::D2,
            is_target: true,
        };
        Window::Hidden(Image::new(device, 0, &shape, trash))
    }

    pub fn resize(&mut self, device: &Device, width: u32, height: u32, trash: Trash) {
        match self {
            Window::Surface { surface, config } => {
                (config.width, config.height) = (width, height);
                surface.configure(device, config);
            }
            Window::Hidden(_) => *self = Self::hidden(device, width, height, trash),
        }
    }

    /// Показывать кадр сразу или дождаться экрана. Если сразу нельзя, остаётся ожидание.
    pub fn show_at_once(&mut self, device: &Device, is_at_once: bool) {
        let mode = if is_at_once { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync };
        if let Window::Surface { surface, config } = self
            && config.present_mode != mode
        {
            config.present_mode = mode;
            surface.configure(device, config);
        }
    }
}

/// Что видеокарта сообщила не вовремя: ошибки и то, что она отвалилась.
#[derive(Default)]
pub struct Complaints {
    errors: Mutex<Vec<String>>,
    lost: Mutex<Option<String>>,
}

impl Complaints {
    /// Пишет в журнал и запоминает для игры.
    pub fn add(&self, text: String) {
        report(&text);
        if let Ok(mut errors) = self.errors.lock() {
            errors.push(text);
        }
    }

    pub fn take(&self) -> Vec<String> {
        self.errors.lock().map(|mut errors| std::mem::take(&mut *errors)).unwrap_or_default()
    }

    pub fn lost(&self) -> Option<String> {
        self.lost.lock().ok()?.clone()
    }
}

/// Открытая видеокарта.
pub struct Opened {
    pub device: Device,
    pub queue: Queue,
    pub surface: Option<(Surface<'static>, SurfaceConfiguration)>,
    pub name: String,
    pub complaints: Arc<Complaints>,
}

/// Имя видеокарты. В браузере WebGPU его скрывает, его знает запасной холст WebGL.
#[cfg(not(target_arch = "wasm32"))]
fn read_name(info: &AdapterInfo) -> String {
    info.name.clone()
}

#[cfg(target_arch = "wasm32")]
fn read_name(_: &AdapterInfo) -> String {
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{OffscreenCanvas, WebGl2RenderingContext as Gl};
    const UNMASKED_RENDERER: u32 = 0x9246;
    let read = || {
        let gl = OffscreenCanvas::new(1, 1).ok()?.get_context("webgl2").ok()??.dyn_into::<Gl>().ok()?;
        let key = if gl.get_extension("WEBGL_debug_renderer_info").ok()?.is_some() { UNMASKED_RENDERER } else { Gl::RENDERER };
        let name = gl.get_parameter(key).ok()?.as_string();
        if let Ok(Some(extension)) = gl.get_extension("WEBGL_lose_context") {
            let lose = js_sys::Reflect::get(&extension, &JsValue::from_str("loseContext")).ok()?.dyn_into::<js_sys::Function>().ok()?;
            lose.call0(&extension).ok()?;
        }
        name
    };
    read().unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn report(error: &str) {
    eprintln!("Видеокарта: {error}");
}

#[cfg(target_arch = "wasm32")]
fn report(error: &str) {
    web_sys::console::error_1(&format!("Видеокарта: {error}").into());
}

/// Цвет уходит на экран уже готовым, поэтому вид с переводом в sRGB не годится.
fn configure(
    surface: &Surface,
    adapter: &Adapter,
    device: &Device,
    (width, height): (u32, u32),
) -> Result<SurfaceConfiguration, OpenError> {
    let default = surface.get_default_config(adapter, width, height).ok_or_else(|| failure("окно не подходит видеокарте"))?;
    let abilities = surface.get_capabilities(adapter);
    let format = abilities.formats.iter().copied().find(|format| *format == format.remove_srgb_suffix()).unwrap_or(default.format);
    let is_opaque = abilities.alpha_modes.contains(&CompositeAlphaMode::Opaque);
    let config =
        SurfaceConfiguration { format, alpha_mode: if is_opaque { CompositeAlphaMode::Opaque } else { default.alpha_mode }, ..default };
    surface.configure(device, &config);
    Ok(config)
}

pub async fn open(target: Option<SurfaceTarget<'static>>, size: (u32, u32)) -> Result<Opened, OpenError> {
    #[cfg(target_arch = "wasm32")]
    super::hooks::install();
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let surface = target.map(|target| instance.create_surface(target).map_err(failure)).transpose()?;
    let options = RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        compatible_surface: surface.as_ref(),
        ..Default::default()
    };
    let adapter = instance.request_adapter(&options).await.map_err(failure)?;
    let wanted = Features::RG11B10UFLOAT_RENDERABLE | Features::TIMESTAMP_QUERY | Features::FLOAT32_FILTERABLE;
    let description =
        DeviceDescriptor { required_features: adapter.features() & wanted, required_limits: adapter.limits(), ..Default::default() };
    let (device, queue) = adapter.request_device(&description).await.map_err(failure)?;
    let complaints = Arc::new(Complaints::default());
    let (errors, lost) = (Arc::clone(&complaints), Arc::clone(&complaints));
    device.on_uncaptured_error(Arc::new(move |error: Error| errors.add(error.to_string())));
    device.set_device_lost_callback(move |reason, message| {
        if let Ok(mut lost) = lost.lost.lock()
            && reason != DeviceLostReason::Destroyed
        {
            *lost = Some(message);
        }
    });
    let surface = match surface {
        Some(surface) => {
            let config = configure(&surface, &adapter, &device, size)?;
            Some((surface, config))
        }
        None => None,
    };
    let name = read_name(&adapter.get_info());
    Ok(Opened { device, queue, surface, name, complaints })
}
