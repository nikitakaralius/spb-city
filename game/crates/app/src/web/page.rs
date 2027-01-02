use super::crew::Workers;
use super::listen::listen;
use super::phone_keyboard::PhoneKeyboard;
use super::platform::{BrowserStorage, PageClock, PageHome, PageSpeakers, SiteFiles, is_mobile, pause, watch_battery};
use super::{Luggage, complain, window};
use crate::bench::Bench;
use crate::game::{Game, WindowSize};
use crate::input::{InputEvent, MouseButton};
use crate::launch::LaunchOptions;
use crate::platform::{FileAnswer, Files, Platform};
use crate::screen::hero;
use crate::screen::pages::Page;
use crate::spy;
use gpu::SurfaceTarget;
use gpu::draw::Renderer;
use render::shared_uniforms::SharedUniforms;
use shared::city::City;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Event, HtmlCanvasElement, KeyboardEvent, MouseEvent, PointerEvent, WheelEvent};

#[wasm_bindgen]
extern "C" {
    /// Страница показывает, что играть дальше нельзя.
    #[wasm_bindgen(js_name = showFailure)]
    fn show_failure(reason: &str);
}

#[wasm_bindgen(inline_js = r#"
export const captureMouse = (canvas) =>
  canvas.requestPointerLock()?.catch?.(() => document.dispatchEvent(new Event('pointerlockerror')));
"#)]
extern "C" {
    /// Об отказе скажет `pointerlockerror`: сам браузер шлёт его не всегда.
    #[wasm_bindgen(js_name = captureMouse)]
    fn capture_mouse(canvas: &HtmlCanvasElement);
}

pub fn document() -> Document {
    window().document().expect("у страницы есть документ")
}

fn size_of(canvas: &HtmlCanvasElement) -> WindowSize {
    WindowSize {
        width: f64::from(canvas.client_width().max(1)),
        height: f64::from(canvas.client_height().max(1)),
        pixel_ratio: window().device_pixel_ratio(),
    }
}

/// События ждут кадра: игра не слушает их посреди своего шага.
pub type Mail = Rc<RefCell<Vec<InputEvent>>>;

fn button_of(event: &MouseEvent) -> Option<MouseButton> {
    Some(match event.button() {
        0 => MouseButton::Left,
        1 => MouseButton::Middle,
        2 => MouseButton::Right,
        _ => return None,
    })
}

/// Строка и страница прокрутки в точках.
const LINE: f64 = 40.;
const SHEET: f64 = 800.;

fn listen_keyboard(mail: &Mail) {
    let inbox = Rc::clone(mail);
    listen(&window(), "keydown", move |event: KeyboardEvent| {
        let has_modifier = event.ctrl_key() || event.meta_key();
        let (code, key) = (event.code(), event.key());
        // у экранной клавиатуры телефона есть только имя клавиши
        let code = if code.is_empty() { key.clone() } else { code };
        // сочетания и клавиши F1…F12 остаются браузеру
        let is_browsers = has_modifier || (code.starts_with('F') && code[1..].parse::<u8>().is_ok());
        if !is_browsers {
            event.prevent_default();
        }
        let mut inbox = inbox.borrow_mut();
        inbox.push(InputEvent::KeyDown { code, is_repeat: event.repeat() });
        if !has_modifier && key.chars().count() == 1 {
            inbox.push(InputEvent::Text(key));
        }
    });
    let inbox = Rc::clone(mail);
    listen(&window(), "keyup", move |event: KeyboardEvent| inbox.borrow_mut().push(InputEvent::KeyUp { code: event.code() }));
}

fn listen_mouse(canvas: &HtmlCanvasElement, mail: &Mail) {
    let inbox = Rc::clone(mail);
    let focused = canvas.clone();
    listen(canvas, "mousedown", move |event: MouseEvent| {
        event.prevent_default();
        let _ = focused.focus();
        inbox.borrow_mut().extend(button_of(&event).map(InputEvent::MouseDown));
    });
    let inbox = Rc::clone(mail);
    listen(&window(), "mouseup", move |event: MouseEvent| inbox.borrow_mut().extend(button_of(&event).map(InputEvent::MouseUp)));
    let inbox = Rc::clone(mail);
    listen(&window(), "mousemove", move |event: MouseEvent| {
        inbox.borrow_mut().push(if document().pointer_lock_element().is_some() {
            InputEvent::Look { dx: event.movement_x().into(), dy: event.movement_y().into() }
        } else {
            InputEvent::Point { x: event.client_x().into(), y: event.client_y().into() }
        });
    });
    let inbox = Rc::clone(mail);
    listen(canvas, "wheel", move |event: WheelEvent| {
        event.prevent_default();
        let step = match event.delta_mode() {
            WheelEvent::DOM_DELTA_LINE => LINE,
            WheelEvent::DOM_DELTA_PAGE => SHEET,
            _ => 1.,
        };
        inbox.borrow_mut().push(InputEvent::Wheel(event.delta_y() * step));
    });
    listen(&window(), "contextmenu", |event: Event| event.prevent_default());
}

fn listen_touch(canvas: &HtmlCanvasElement, mail: &Mail) {
    let on = |name: &str, tell: fn(u64, f64, f64) -> InputEvent| {
        let inbox = Rc::clone(mail);
        listen(canvas, name, move |event: PointerEvent| {
            if event.pointer_type() == "mouse" {
                return;
            }
            // без этого браузер пришлёт следом ещё и щелчок мышью
            event.prevent_default();
            inbox.borrow_mut().push(tell(event.pointer_id() as u64, event.client_x().into(), event.client_y().into()));
        });
    };
    on("pointerdown", |id, x, y| InputEvent::TouchDown { id, x, y });
    on("pointermove", |id, x, y| InputEvent::TouchMove { id, x, y });
    on("pointerup", |id, _, _| InputEvent::TouchUp { id });
    on("pointercancel", |id, _, _| InputEvent::TouchUp { id });
}

/// Чья сейчас мышь.
#[derive(Debug, Default)]
struct Mouse {
    is_captured: Cell<bool>,
    /// Просьба к браузеру ещё без ответа.
    is_asked: Cell<bool>,
    is_refused: Cell<bool>,
}

fn listen_capture(mail: &Mail, mouse: &Rc<Mouse>) {
    let (inbox, seen) = (Rc::clone(mail), Rc::clone(mouse));
    listen(&document(), "pointerlockchange", move |_: Event| {
        let is_captured = document().pointer_lock_element().is_some();
        seen.is_captured.set(is_captured);
        seen.is_asked.set(false);
        inbox.borrow_mut().push(InputEvent::Captured(is_captured));
    });
    // сразу после Escape браузер мышь не отдаёт: игра идёт, следующий щелчок попросит снова
    let seen = Rc::clone(mouse);
    listen(&document(), "pointerlockerror", move |_: Event| {
        seen.is_asked.set(false);
        seen.is_refused.set(true);
    });
    for (name, is_focused) in [("focus", true), ("blur", false)] {
        let inbox = Rc::clone(mail);
        listen(&window(), name, move |_: Event| inbox.borrow_mut().push(InputEvent::Focused(is_focused)));
    }
}

struct Running {
    canvas: HtmlCanvasElement,
    game: Game,
    mail: Mail,
    mouse: Rc<Mouse>,
    told_left: usize,
    phone_keyboard: Option<PhoneKeyboard>,
    bench: Option<Bench>,
    is_measured: bool,
    /// Игрок вошёл в город: случайно закрыть страницу нельзя.
    is_playing: Rc<Cell<bool>>,
}

impl Running {
    fn take_mail(&mut self) {
        if self.mouse.is_refused.take() {
            self.game.world.input.wants_capture = false;
        }
        for event in std::mem::take(&mut *self.mail.borrow_mut()) {
            if event == InputEvent::Captured(false) {
                self.game.world.input.wants_capture = false;
            }
            self.game.handle(&event);
        }
    }

    fn follow_typing(&mut self) {
        let is_typing = self.game.world.screen.is_typing();
        if let Some(keyboard) = &mut self.phone_keyboard {
            keyboard.follow(is_typing);
        }
    }

    /// Захватывает или отпускает мышь, как просит игра.
    fn follow_capture(&mut self) {
        let wanted = self.game.world.input.wants_capture;
        let Mouse { is_captured, is_asked, .. } = &*self.mouse;
        if self.game.world.platform.is_mobile || wanted == is_captured.get() || is_asked.get() {
            return;
        }
        is_asked.set(true);
        if wanted {
            capture_mouse(&self.canvas);
        } else {
            document().exit_pointer_lock();
        }
    }

    /// Сколько осталось догрузить, пишет в `data-left` страницы: по нему проверки знают, что город готов.
    fn tell_left(&mut self) {
        let left = if self.game.world.is_veiled { self.game.world.left } else { 0 };
        if left != self.told_left
            && let Some(page) = document().document_element()
        {
            self.told_left = left;
            let _ = page.set_attribute("data-left", &left.to_string());
        }
    }

    /// Кадр игры или замера. Итог замера ложится в `data-bench` страницы.
    fn step(&mut self, now: f64) -> Result<(), String> {
        let Some(bench) = &mut self.bench else {
            self.game.frame(now);
            let is_ready = self.game.world.launch.is_bench && !self.is_measured && !self.game.world.is_veiled;
            if is_ready {
                self.bench = Some(Bench::new(now));
                tell_bench("идёт");
            }
            return Ok(());
        };
        if bench.frame(&mut self.game, now) {
            return Ok(());
        }
        let report = self.bench.take().expect("замер только что шёл").finish(&mut self.game);
        self.is_measured = true;
        tell_bench(&serde_json::to_string(&report).map_err(|error| error.to_string())?);
        Ok(())
    }

    /// Ошибка: дальше играть нельзя.
    fn draw(&mut self, now: f64) -> Result<(), String> {
        let size = size_of(&self.canvas);
        if size != self.game.window() {
            self.game.resize(size);
        }
        self.take_mail();
        self.step(now)?;
        self.tell_left();
        self.is_playing.set(!self.game.world.is_veiled && self.game.world.screen.page() != Page::Start);
        self.follow_capture();
        self.follow_typing();
        if self.game.take_full_screen() {
            toggle_full_screen();
        }
        for complaint in self.game.stage.renderer.take_errors() {
            complain(&format!("Видеокарта жалуется: {complaint}"));
        }
        match self.game.stage.renderer.lost() {
            Some(reason) => Err(format!("Видеокарта отключилась: {reason}")),
            None => Ok(()),
        }
    }
}

/// Игра глазами проверок.
#[wasm_bindgen]
pub struct Spy(Rc<RefCell<Running>>);

#[wasm_bindgen]
impl Spy {
    /// Строка JSON.
    pub fn state(&self) -> String {
        spy::describe(&self.0.borrow().game).to_string()
    }

    /// Сколько байт занял wasm страницы.
    pub fn memory(&self) -> f64 {
        (core::arch::wasm32::memory_size(0) * 65536) as f64
    }
}

fn tell_bench(news: &str) {
    if let Some(page) = document().document_element() {
        let _ = page.set_attribute("data-bench", news);
    }
}

fn toggle_full_screen() {
    let document = document();
    if document.fullscreen_element().is_some() {
        document.exit_fullscreen();
    } else if let Some(page) = document.document_element() {
        let _ = page.request_fullscreen();
    }
}

type FrameCall = Closure<dyn FnMut(f64)>;

fn next_frame(draw: &FrameCall) {
    window().request_animation_frame(draw.as_ref().unchecked_ref()).expect("страница рисует кадры");
}

/// Ctrl+W посреди игры не должен её закрывать: браузер переспросит. Если игра обновляет страницу сама, вопроса нет.
fn guard_leaving(is_playing: Rc<Cell<bool>>, is_reloading: Rc<Cell<bool>>) {
    listen(&window(), "beforeunload", move |event: Event| {
        if is_playing.get() && !is_reloading.get() {
            event.prevent_default();
        }
    });
}

/// Как часто спрятанная вкладка слушает сервер, мс. Браузер может делать это и реже.
const HIDDEN_PAUSE: i32 = 1000;

/// Спрятанной вкладке кадров не дают, а сервер шлёт новости дальше.
fn listen_hidden(running: Rc<RefCell<Running>>) {
    let call = Closure::<dyn FnMut()>::new(move || {
        if document().hidden()
            && let Ok(mut running) = running.try_borrow_mut()
        {
            let now = running.game.world.platform.clock.now();
            running.game.listen(now);
        }
    });
    let timer = window().set_interval_with_callback_and_timeout_and_arguments_0(call.as_ref().unchecked_ref(), HIDDEN_PAUSE);
    timer.expect("у страницы есть часы");
    call.forget();
}

/// Ведёт игру кадр за кадром, пока открыта страница.
fn run(running: Running) -> Spy {
    let running = Rc::new(RefCell::new(running));
    let drawn = Rc::clone(&running);
    let frame: Rc<RefCell<Option<FrameCall>>> = Rc::default();
    let again = Rc::clone(&frame);
    *frame.borrow_mut() = Some(Closure::new(move |_| {
        let mut running = drawn.borrow_mut();
        let now = running.game.world.platform.clock.now();
        match running.draw(now) {
            Ok(()) => next_frame(again.borrow().as_ref().expect("кадр ссылается на себя")),
            Err(reason) => show_failure(&reason),
        }
    }));
    next_frame(frame.borrow().as_ref().expect("только что положили"));
    let touched = Rc::clone(&running);
    listen(&window(), "touchend", move |_: Event| {
        let mut running = touched.borrow_mut();
        running.take_mail();
        running.follow_typing();
    });
    let hidden = Rc::clone(&running);
    listen(&document(), "visibilitychange", move |_: Event| hidden.borrow_mut().game.sleep(document().hidden()));
    listen_hidden(Rc::clone(&running));
    Spy(running)
}

async fn wait_for_hero(files: &dyn Files, size: &WindowSize) -> FileAnswer {
    let is_tall = hero::is_tall(size.width, size.height);
    loop {
        match hero::bytes_of(files, is_tall) {
            FileAnswer::Waiting => pause(10).await,
            answer => return answer,
        }
    }
}

pub async fn open(canvas: HtmlCanvasElement, luggage: Luggage) -> Result<Spy, String> {
    std::panic::set_hook(Box::new(|panic| {
        complain(&format!("Игра сломалась: {panic}"));
        show_failure(&panic.to_string());
    }));
    let size = size_of(&canvas);
    let (width, height) = size.in_pixels();
    let shared = SharedUniforms::default();
    let renderer = Renderer::open(SurfaceTarget::Canvas(canvas.clone()), width, height, shared.all()).await;
    let renderer = renderer.map_err(|error| error.to_string())?;
    let city = City::open(&luggage.city.to_vec(), &luggage.routes.to_vec());
    let city = city.map_err(|error| format!("карта города не разобралась: {error:?}"))?;
    let options = LaunchOptions::from_query(&window().location().search().unwrap_or_default());
    let is_mobile = is_mobile();
    let home = PageHome::default();
    let is_reloading = Rc::clone(&home.is_reloading);
    let platform = Platform {
        clock: Rc::new(PageClock),
        files: Rc::new(SiteFiles::default()),
        storage: Rc::new(BrowserStorage),
        threads: Rc::new(Workers::new(luggage, is_mobile)),
        speakers: Some(Rc::new(PageSpeakers)),
        is_mobile,
        is_on_battery: watch_battery(),
        screen_rate: None,
        home: Rc::new(home),
    };
    let is_playing = Rc::<Cell<bool>>::default();
    guard_leaving(Rc::clone(&is_playing), is_reloading);
    // держим до первого кадра, чтобы за страницей сразу стояла та же картинка
    let _hero = wait_for_hero(&*platform.files, &size).await;
    let game = Game::new(renderer, shared, Arc::new(city), platform, options, size);
    let (mail, mouse) = (Mail::default(), Rc::default());
    listen_keyboard(&mail);
    listen_mouse(&canvas, &mail);
    listen_touch(&canvas, &mail);
    listen_capture(&mail, &mouse);
    let _ = canvas.focus();
    let phone_keyboard = is_mobile.then(|| PhoneKeyboard::new(&mail)).flatten();
    let mut running =
        Running { canvas, game, mail, mouse, told_left: usize::MAX, phone_keyboard, bench: None, is_measured: false, is_playing };
    let now = running.game.world.platform.clock.now();
    running.draw(now)?;
    Ok(run(running))
}
