//! Копит команды одной отправки: проходы, очистки, сведение черновиков.

use super::images::StoredTarget;
use super::numbers::NumberList;
use crate::device::{Answers, Command, Commands, Gpu, Image, Pass, Rect};
use crate::scene::TargetKey;
use crate::wgsl::ImageKind;
use std::collections::HashMap;
use std::rc::Rc;
use wgpu::PollType;

/// Куда сейчас рисуют и что с открытым проходом.
pub struct At {
    pub target: Option<TargetKey>,
    pub to: Rc<StoredTarget>,
    pub layer: u32,
    pub viewport: Rect,
    pub scissor: Rect,
    pub is_clearing: bool,
    pub clears_depth: bool,
    pub is_forgotten: bool,
    pub background: [f64; 4],
    /// готовится проход без глубины: она ему не нужна
    pub ignores_depth: bool,
    /// проход открыт без глубины
    is_flat: bool,
    /// проход уже открыт, и команды рисования идут в него
    is_open: bool,
    open_viewport: Rect,
    open_scissor: Rect,
    /// место последнего прохода в списке команд
    pass_at: Option<usize>,
    /// в картинку рисовали с тех пор, как в неё зашли
    is_dirty: bool,
}

pub fn whole(to: &StoredTarget) -> Rect {
    Rect { x: 0, y: 0, width: to.width, height: to.height }
}

pub struct Recorder {
    pub gpu: Gpu,
    pub commands: Commands,
    pub list: NumberList,
    pub answers: Answers,
    /// номер текущей отправки
    pub turn: u32,
    pub at: At,
    pub screen: Rc<StoredTarget>,
    /// прозрачная картинка поверх экрана
    pub over: Option<Rc<Image>>,
    /// показать кадр в ближайшую отправку
    pub is_shown: bool,
    /// идёт подготовка прохода: свою же картинку читать нельзя
    pub is_preparing: bool,
    pub empty: HashMap<ImageKind, Rc<Image>>,
}

impl Recorder {
    pub fn new(mut gpu: Gpu, width: u32, height: u32) -> Self {
        let screen = Self::create_screen(&mut gpu, width, height);
        let alignment = gpu.device.limits().min_uniform_buffer_offset_alignment;
        let at = At {
            target: None,
            layer: 0,
            viewport: whole(&screen),
            scissor: whole(&screen),
            is_clearing: false,
            clears_depth: false,
            is_forgotten: false,
            background: [0.; 4],
            ignores_depth: false,
            is_flat: false,
            is_open: false,
            open_viewport: whole(&screen),
            open_scissor: whole(&screen),
            pass_at: None,
            is_dirty: false,
            to: Rc::clone(&screen),
        };
        Self {
            gpu,
            commands: Commands::default(),
            list: NumberList::new(alignment),
            answers: Answers::default(),
            turn: 0,
            at,
            screen,
            over: None,
            is_shown: false,
            is_preparing: false,
            empty: HashMap::new(),
        }
    }

    /// is_flat: глубина этим рисованиям не нужна. covers: они закроют всю картинку, старое содержимое загружать незачем.
    pub fn open(&mut self, is_flat: bool, covers: bool) {
        let at = &mut self.at;
        let is_same = at.is_open && at.is_flat == is_flat && !at.is_clearing && !at.clears_depth;
        if is_same && at.viewport == at.open_viewport && at.scissor == at.open_scissor {
            return;
        }
        let to = &at.to;
        let pass = Pass {
            color: Rc::clone(to.draft.as_ref().unwrap_or(&to.color)),
            layer: if to.draft.is_some() { 0 } else { at.layer },
            resolve: to.draft.is_some().then(|| Rc::clone(&to.color)),
            depth: if is_flat { None } else { to.depth.clone() },
            clears_color: at.is_clearing || at.is_forgotten || covers,
            clears_depth: at.clears_depth,
            drops_color: false,
            drops_depth: false,
            background: at.background,
            viewport: at.viewport,
            scissor: at.scissor,
        };
        at.pass_at = Some(self.commands.list.len());
        self.commands.push(Command::Pass(pass));
        (at.is_clearing, at.clears_depth, at.is_forgotten) = (false, false, false);
        (at.is_open, at.is_dirty, at.is_flat) = (true, true, is_flat);
        (at.open_viewport, at.open_scissor) = (at.viewport, at.scissor);
        self.is_shown |= Rc::ptr_eq(&at.to, &self.screen);
    }

    fn last_pass(&mut self) -> Option<&mut Pass> {
        match self.commands.list.get_mut(self.at.pass_at?) {
            Some(Command::Pass(pass)) => Some(pass),
            _ => None,
        }
    }

    /// Закрывает проход: недоделанная очистка, глубина для шейдеров, уменьшенные копии. is_gone: игра ушла из картинки.
    pub fn leave(&mut self, is_gone: bool) {
        if self.at.is_clearing || self.at.clears_depth {
            self.open(false, false);
        }
        if self.at.is_dirty {
            let to = Rc::clone(&self.at.to);
            // крупный черновик уже сведён, хранить его незачем
            if to.draft.is_some()
                && is_gone
                && let Some(pass) = self.last_pass()
            {
                pass.drops_color = true;
                pass.drops_depth |= to.read_depth.is_none();
            }
            if let (Some(from), Some(read)) = (&to.depth, &to.read_depth) {
                self.commands.push(Command::ResolveDepth { from: Rc::clone(from), to: Rc::clone(read) });
            }
            if to.color.has_mips {
                self.commands.push(Command::Mipmaps { image: Rc::clone(&to.color), layer: Some(self.at.layer) });
            }
        }
        (self.at.is_open, self.at.is_dirty, self.at.is_forgotten) = (false, false, false);
    }

    pub fn forget_depth(&mut self) {
        if self.at.is_open
            && self.at.to.read_depth.is_none()
            && let Some(pass) = self.last_pass()
        {
            pass.drops_depth = true;
        }
    }

    pub fn clear(&mut self, is_color: bool, is_depth: bool, background: [f64; 4]) {
        let to = Rc::clone(&self.at.to);
        let depth = to.depth.clone().filter(|_| is_depth);
        self.leave(false);
        if self.at.scissor == whole(&to) {
            self.at.background = background;
            self.at.is_clearing = is_color;
            self.at.clears_depth = depth.is_some();
            return;
        }
        let (layer, rect) = (self.at.layer, self.at.scissor);
        self.commands.push(Command::Fill { color: Rc::clone(&to.color), layer, depth, background, rect });
        self.at.is_dirty = true;
        self.is_shown |= Rc::ptr_eq(&to, &self.screen);
    }

    /// Отправляет накопленное. Кадр при этом показывается, если его рисовали.
    pub fn flush(&mut self) {
        self.leave(false);
        if std::mem::take(&mut self.is_shown) {
            self.commands.push(Command::Present { image: Rc::clone(&self.screen.color), over: self.over.clone() });
        }
        if !self.commands.is_empty() {
            let is_timed = self.answers.is_timed(self.turn);
            self.gpu.run(&self.commands, &self.list.words, self.turn, is_timed);
        }
        self.commands.clear();
        self.list.clear();
        self.at.pass_at = None;
        self.turn += 1;
        self.gpu.sweep();
        self.poll();
    }

    /// Посреди кадра показывать его рано.
    pub fn flush_partway(&mut self) {
        self.leave(false);
        let is_shown = std::mem::take(&mut self.is_shown);
        self.flush();
        self.is_shown = is_shown;
    }

    fn poll(&mut self) {
        // в браузере ответы приходят сами
        self.gpu.device.poll(PollType::Poll).ok();
    }

    /// Забирает пришедшие ответы видеокарты.
    pub fn receive(&mut self) {
        self.poll();
        self.gpu.read_clocks();
        let answers = self.gpu.questions.take();
        self.answers.receive(answers, self.turn);
    }

    pub fn resize_screen(&mut self, width: u32, height: u32) {
        let was_screen = Rc::ptr_eq(&self.at.to, &self.screen);
        self.flush_partway();
        self.is_shown = false;
        self.screen = Self::create_screen(&mut self.gpu, width, height);
        if was_screen {
            self.at.to = Rc::clone(&self.screen);
            self.at.viewport = whole(&self.screen);
            self.at.scissor = whole(&self.screen);
        }
    }
}
