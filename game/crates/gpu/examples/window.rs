//! Окно с вращающейся сценой. Закрывается само через пять секунд.

#[cfg(not(target_arch = "wasm32"))]
mod stage;

#[cfg(not(target_arch = "wasm32"))]
mod app {
    use super::stage::Stage;
    use gpu::draw::Renderer;
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::ActiveEventLoop;
    use winit::window::{Window, WindowId};

    const SHOWN: Duration = Duration::from_secs(5);

    struct Running {
        window: Arc<Window>,
        renderer: Renderer,
        stage: Stage,
        started: Instant,
        frames: u32,
    }

    #[derive(Default)]
    pub struct App(Option<Running>);

    impl ApplicationHandler for App {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            let window = events.create_window(Window::default_attributes().with_title("Сцена")).expect("окно открылось");
            let window = Arc::new(window);
            let size = window.inner_size();
            let shared = Stage::shared();
            let renderer =
                pollster::block_on(Renderer::open(Arc::clone(&window), size.width, size.height, &shared)).expect("видеокарта есть");
            println!("{}, {} на {}", renderer.gpu_name(), size.width, size.height);
            let stage = Stage::new(&shared, size.width, size.height);
            window.request_redraw();
            self.0 = Some(Running { window, renderer, stage, started: Instant::now(), frames: 0 });
        }

        fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let Some(Running { window, renderer, stage, started, frames }) = &mut self.0 else { return };
            match event {
                WindowEvent::CloseRequested => events.exit(),
                WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                    renderer.set_window_size(size.width, size.height);
                    renderer.set_size(size.width, size.height);
                    stage.overlay.set_size(&mut stage.store, size.width, size.height);
                    stage.aspect = f64::from(size.width) / f64::from(size.height);
                }
                WindowEvent::RedrawRequested => {
                    stage.draw(renderer, started.elapsed().as_secs_f64());
                    renderer.finish();
                    *frames += 1;
                    if started.elapsed() > SHOWN {
                        println!("кадров: {frames}, ошибок: {}", renderer.take_errors().len());
                        events.exit();
                    } else {
                        window.request_redraw();
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let events = winit::event_loop::EventLoop::new().expect("окна доступны");
    events.run_app(&mut app::App::default()).expect("окно закрылось само");
}

#[cfg(target_arch = "wasm32")]
fn main() {}
