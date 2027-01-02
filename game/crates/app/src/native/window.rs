use super::bench;
use super::platform_of;
use crate::bench::Bench;
use crate::game::{Game, WindowSize, open_city};
use crate::input::{InputEvent, MouseButton};
use crate::launch::Command;
use crate::platform::Platform;
use gpu::draw::Renderer;
use render::shared_uniforms::SharedUniforms;
use std::sync::Arc;
use std::time::Duration;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

const TITLE: &str = "Петербург";
/// Строка прокрутки в точках, как в браузере.
const LINE: f64 = 40.;
/// Кадру ещё не время: столько подождать и спросить снова.
const EARLY: Duration = Duration::from_millis(1);

struct Running {
    window: Arc<Window>,
    game: Game,
    bench: Option<Bench>,
    is_captured: bool,
    is_hidden: bool,
}

struct App {
    command: Command,
    running: Option<Running>,
    failure: Option<String>,
}

fn size_of(window: &Window) -> WindowSize {
    let ratio = window.scale_factor();
    let size = window.inner_size().to_logical(ratio);
    WindowSize { width: size.width, height: size.height, pixel_ratio: ratio }
}

fn mouse_button(button: winit::event::MouseButton) -> Option<MouseButton> {
    match button {
        winit::event::MouseButton::Left => Some(MouseButton::Left),
        winit::event::MouseButton::Right => Some(MouseButton::Right),
        winit::event::MouseButton::Middle => Some(MouseButton::Middle),
        _ => None,
    }
}

/// Имя клавиши как в браузере. Названия в winit те же, кроме клавиш Cmd и Windows.
fn code_of(key: PhysicalKey) -> Option<String> {
    let PhysicalKey::Code(code) = key else { return None };
    Some(match code {
        winit::keyboard::KeyCode::SuperLeft => "MetaLeft".into(),
        winit::keyboard::KeyCode::SuperRight => "MetaRight".into(),
        code => format!("{code:?}"),
    })
}

impl Running {
    fn open(events: &ActiveEventLoop, command: &Command) -> Result<Self, String> {
        let mut platform: Platform = platform_of(command, !command.options.is_bench)?;
        let (width, height) = command.size.unwrap_or((1440, 900));
        let attributes = Window::default_attributes().with_title(TITLE).with_inner_size(LogicalSize::new(width, height));
        let window = Arc::new(events.create_window(attributes).map_err(|error| error.to_string())?);
        platform.screen_rate =
            window.current_monitor().and_then(|screen| screen.refresh_rate_millihertz()).map(|rate| f64::from(rate) / 1000.);
        let size = size_of(&window);
        let (width, height) = size.in_pixels();
        let shared = SharedUniforms::default();
        let opened = pollster::block_on(Renderer::open(Arc::clone(&window), width, height, shared.all()));
        let renderer = opened.map_err(|error| error.to_string())?;
        let city = open_city(&*platform.files)?.ok_or("карта города не прочиталась")?;
        let game = Game::new(renderer, shared, city, platform, command.options.clone(), size);
        window.request_redraw();
        Ok(Self { window, game, bench: None, is_captured: false, is_hidden: false })
    }

    /// Захватывает или отпускает мышь, как просит игра.
    fn follow_capture(&mut self) {
        let wanted = self.game.world.input.wants_capture;
        if wanted == self.is_captured {
            return;
        }
        let mode = if wanted { CursorGrabMode::Locked } else { CursorGrabMode::None };
        let mut done = self.window.set_cursor_grab(mode);
        if wanted && done.is_err() {
            done = self.window.set_cursor_grab(CursorGrabMode::Confined);
        }
        if done.is_ok() {
            self.window.set_cursor_visible(!wanted);
            self.is_captured = wanted;
            self.game.handle(&InputEvent::Captured(wanted));
        } else {
            self.game.world.input.wants_capture = self.is_captured;
        }
    }

    /// Отпускает мышь сам: окно потеряло внимание.
    fn lose_capture(&mut self) {
        self.game.world.input.wants_capture = false;
        self.follow_capture();
    }

    /// Рисует кадр. false: пора закрываться.
    fn draw(&mut self, is_bench: bool) -> Result<bool, String> {
        let is_unlimited = self.game.is_unlimited();
        self.game.stage.renderer.show_at_once(is_unlimited);
        let now = self.game.world.platform.clock.now();
        if let Some(bench) = &mut self.bench {
            if !bench.frame(&mut self.game, now) {
                let report = self.bench.take().expect("замер только что шёл").finish(&mut self.game);
                bench::tell(&report)?;
                return Ok(false);
            }
        } else if !self.game.frame(now) {
            std::thread::sleep(EARLY);
            return Ok(true);
        } else if is_bench && !self.game.world.is_veiled {
            self.bench = Some(Bench::new(now));
        }
        self.follow_capture();
        if self.game.take_full_screen() {
            let is_full = self.window.fullscreen().is_some();
            self.window.set_fullscreen((!is_full).then_some(Fullscreen::Borderless(None)));
        }
        for complaint in self.game.stage.renderer.take_errors() {
            eprintln!("Видеокарта жалуется: {complaint}");
        }
        if let Some(reason) = self.game.stage.renderer.lost() {
            return Err(format!("Видеокарта отключилась: {reason}"));
        }
        Ok(!self.game.take_exit())
    }

    fn in_points(&self, x: f64, y: f64) -> (f64, f64) {
        let ratio = self.window.scale_factor();
        (x / ratio, y / ratio)
    }

    fn take_input(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                let code = code_of(event.physical_key);
                if event.state == ElementState::Released {
                    code.into_iter().for_each(|code| self.game.handle(&InputEvent::KeyUp { code }));
                    return;
                }
                if let Some(code) = code {
                    self.game.handle(&InputEvent::KeyDown { code, is_repeat: event.repeat });
                }
                if let Some(text) = event.text.filter(|text| !text.chars().any(char::is_control)) {
                    self.game.handle(&InputEvent::Text(text.to_string()));
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let Some(button) = mouse_button(button) else { return };
                let is_down = state == ElementState::Pressed;
                self.game.handle(&if is_down { InputEvent::MouseDown(button) } else { InputEvent::MouseUp(button) });
            }
            WindowEvent::CursorMoved { position, .. } if !self.is_captured => {
                let (x, y) = self.in_points(position.x, position.y);
                self.game.handle(&InputEvent::Point { x, y });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let down = match delta {
                    MouseScrollDelta::LineDelta(_, up) => -f64::from(up) * LINE,
                    MouseScrollDelta::PixelDelta(up) => -up.y / self.window.scale_factor(),
                };
                self.game.handle(&InputEvent::Wheel(down));
            }
            WindowEvent::Touch(touch) => {
                let ((x, y), id) = (self.in_points(touch.location.x, touch.location.y), touch.id);
                self.game.handle(&match touch.phase {
                    TouchPhase::Started => InputEvent::TouchDown { id, x, y },
                    TouchPhase::Moved => InputEvent::TouchMove { id, x, y },
                    TouchPhase::Ended | TouchPhase::Cancelled => InputEvent::TouchUp { id },
                });
            }
            _ => {}
        }
    }
}

impl App {
    fn fail(&mut self, events: &ActiveEventLoop, reason: String) {
        self.failure = Some(reason);
        events.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.running.is_none() {
            match Running::open(events, &self.command) {
                Ok(running) => self.running = Some(running),
                Err(reason) => self.fail(events, reason),
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(running) = &mut self.running else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => running.game.resize(size_of(&running.window)),
            WindowEvent::ScaleFactorChanged { .. } => running.game.resize(size_of(&running.window)),
            WindowEvent::Occluded(is_hidden) => {
                running.is_hidden = is_hidden;
                running.game.sleep(is_hidden);
                if !is_hidden {
                    running.window.request_redraw();
                }
            }
            WindowEvent::Focused(is_focused) => {
                if !is_focused {
                    running.lose_capture();
                }
                running.game.handle(&InputEvent::Focused(is_focused));
            }
            WindowEvent::RedrawRequested => match running.draw(self.command.options.is_bench) {
                Ok(true) if running.is_hidden => {}
                Ok(true) => running.window.request_redraw(),
                Ok(false) => events.exit(),
                Err(reason) => self.fail(events, reason),
            },
            event => running.take_input(event),
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (Some(running), DeviceEvent::MouseMotion { delta: (dx, dy) }) = (&mut self.running, event)
            && running.is_captured
        {
            running.game.handle(&InputEvent::Look { dx, dy });
        }
    }
}

pub fn open(command: &Command) -> Result<(), String> {
    let events = EventLoop::new().map_err(|error| error.to_string())?;
    let mut app = App { command: command.clone(), running: None, failure: None };
    events.run_app(&mut app).map_err(|error| error.to_string())?;
    app.failure.map_or(Ok(()), Err)
}
