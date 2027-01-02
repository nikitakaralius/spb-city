use super::{Bindings, GpuBuffer, Image, PipelineId};
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub struct Pass {
    pub color: Rc<Image>,
    pub layer: u32,
    /// куда свести сглаженную картинку
    pub resolve: Option<Rc<Image>>,
    pub depth: Option<Rc<Image>>,
    pub clears_color: bool,
    pub clears_depth: bool,
    /// после прохода картинка не нужна, сохранять её незачем
    pub drops_color: bool,
    pub drops_depth: bool,
    pub background: [f64; 4],
    pub viewport: Rect,
    pub scissor: Rect,
}

/// Буферы одного рисования: меняются, только когда игра поменяла саму сетку.
pub struct DrawBuffers {
    pub rows: Vec<Rc<GpuBuffer>>,
    pub index: Option<Rc<GpuBuffer>>,
    pub is_wide_index: bool,
}

pub struct Draw {
    pub pipeline: PipelineId,
    pub bindings: Rc<Bindings>,
    /// места чисел в общем буфере, в байтах
    pub shared: u32,
    pub own: u32,
    pub buffers: Rc<DrawBuffers>,
    /// сдвиги буферов в байтах, в `Commands::offsets`; пусто: все с начала
    pub offsets: Range<usize>,
    /// участки, в `Commands::calls`
    pub calls: Range<usize>,
}

pub enum Command {
    Pass(Pass),
    Draw(Draw),
    /// между ними рисуют то, о чём спросят, видно ли его
    ProbeBegin,
    ProbeEnd,
    Copy {
        from: Rc<Image>,
        to: Rc<Image>,
    },
    /// Уменьшенные копии одного слоя или всех. Слоёв много, а проходов в одной отправке Metal даёт не больше 4096.
    Mipmaps {
        image: Rc<Image>,
        layer: Option<u32>,
    },
    ResolveDepth {
        from: Rc<Image>,
        to: Rc<Image>,
    },
    /// показывает картинку в окне, а сверху прозрачную
    Present {
        image: Rc<Image>,
        over: Option<Rc<Image>>,
    },
    /// заливает прямоугольник цветом, а глубину делает самой дальней
    Fill {
        color: Rc<Image>,
        layer: u32,
        depth: Option<Rc<Image>>,
        background: [f64; 4],
        rect: Rect,
    },
}

/// Накопленное за одну отправку; память между кадрами остаётся.
#[derive(Default)]
pub struct Commands {
    pub list: Vec<Command>,
    /// участки: первая вершина, сколько их, первый экземпляр, сколько их
    pub calls: Vec<[u32; 4]>,
    pub offsets: Vec<u32>,
}

impl Commands {
    pub fn push(&mut self, command: Command) {
        self.list.push(command);
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
        self.calls.clear();
        self.offsets.clear();
    }
}
