//! Список команд на проход: числа u32 подряд, первое говорит, что делать.

const PASS: u32 = 1;
const DRAW: u32 = 2;
const COPY: u32 = 3;
const MIPMAPS: u32 = 4;
const RESOLVE_DEPTH: u32 = 5;
const PRESENT: u32 = 6;
const FILL: u32 = 7;
const PROBE_BEGIN: u32 = 8;
const PROBE_END: u32 = 9;

/// Ноль вместо номера: ничего нет.
pub type Id = u32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, PartialEq)]
pub struct Pass {
    pub color: Id,
    pub layer: u32,
    /// куда свести сглаженную картинку
    pub resolve: Id,
    pub depth: Id,
    pub clears_color: bool,
    pub clears_depth: bool,
    /// после прохода картинка не нужна, сохранять её незачем
    pub drops_color: bool,
    pub drops_depth: bool,
    pub background: [f32; 4],
    pub viewport: Rect,
    pub scissor: Rect,
}

#[derive(Debug, PartialEq)]
pub struct Draw<'a> {
    pub pipeline: Id,
    pub bindings: Id,
    /// места чисел в общем буфере, в байтах
    pub shared: u32,
    pub own: u32,
    /// пары: буфер и сдвиг в байтах
    pub buffers: &'a [[u32; 2]],
    pub index: Id,
    /// байт на индекс: 2 или 4
    pub index_size: u32,
    /// участки: первая вершина, сколько их, первый экземпляр, сколько их
    pub calls: &'a [[u32; 4]],
}

#[derive(Debug, PartialEq)]
pub enum Command<'a> {
    Pass(Pass),
    Draw(Draw<'a>),
    /// между ними рисуют то, о чём спросят, видно ли его
    ProbeBegin,
    ProbeEnd,
    Copy {
        from: Id,
        to: Id,
    },
    Mipmaps {
        texture: Id,
    },
    ResolveDepth {
        from: Id,
        to: Id,
    },
    /// показывает картинку на холсте с этим номером
    Present {
        texture: Id,
        screen: u32,
    },
    /// заливает прямоугольник цветом, а глубину делает самой дальней
    Fill {
        color: Id,
        layer: u32,
        depth: Id,
        background: [f32; 4],
        rect: Rect,
    },
}

/// Читает команды одну за другой.
pub struct Commands<'a>(pub &'a [u32]);

impl<'a> Commands<'a> {
    fn take<const N: usize>(&mut self) -> Option<&'a [u32; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(head)
    }
}

fn rect(&[x, y, width, height]: &[u32; 4]) -> Rect {
    Rect { x, y, width, height }
}

impl<'a> Iterator for Commands<'a> {
    type Item = Command<'a>;

    fn next(&mut self) -> Option<Command<'a>> {
        let [kind] = *self.take()?;
        Some(match kind {
            PASS => {
                let [color, layer, resolve, depth, flags] = *self.take()?;
                Command::Pass(Pass {
                    color,
                    layer,
                    resolve,
                    depth,
                    clears_color: flags & 1 != 0,
                    clears_depth: flags & 2 != 0,
                    drops_color: flags & 4 != 0,
                    drops_depth: flags & 8 != 0,
                    background: self.take::<4>()?.map(f32::from_bits),
                    viewport: rect(self.take()?),
                    scissor: rect(self.take()?),
                })
            }
            DRAW => {
                let [pipeline, bindings, shared, own, index, index_size, buffers, calls] = *self.take()?;
                let (pairs, rest) = self.0.split_at_checked(buffers as usize * 2)?;
                let (calls, rest) = rest.split_at_checked(calls as usize * 4)?;
                self.0 = rest;
                let buffers = pairs.as_chunks::<2>().0;
                Command::Draw(Draw { pipeline, bindings, shared, own, buffers, index, index_size, calls: calls.as_chunks::<4>().0 })
            }
            PROBE_BEGIN => Command::ProbeBegin,
            PROBE_END => Command::ProbeEnd,
            COPY => self.take().map(|&[from, to]| Command::Copy { from, to })?,
            MIPMAPS => self.take().map(|&[texture]| Command::Mipmaps { texture })?,
            RESOLVE_DEPTH => self.take().map(|&[from, to]| Command::ResolveDepth { from, to })?,
            PRESENT => self.take().map(|&[texture, screen]| Command::Present { texture, screen })?,
            FILL => {
                let [color, layer, depth] = *self.take()?;
                Command::Fill { color, layer, depth, background: self.take::<4>()?.map(f32::from_bits), rect: rect(self.take()?) }
            }
            _ => panic!("неизвестная команда {kind}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_draw_reads_its_buffers_and_stops_before_next_command() {
        let words = [DRAW, 7, 8, 0, 256, 9, 2, 2, 2, 10, 0, 11, 16, 3, 6, 0, 1, 12, 9, 0, 1, PRESENT, 5, 1];

        let commands: Vec<Command> = Commands(&words).collect();

        let Command::Draw(draw) = &commands[0] else { panic!("первая команда не рисует") };
        assert_eq!(
            (draw.pipeline, draw.own, draw.buffers, draw.calls),
            (7, 256, &[[10, 0], [11, 16]][..], &[[3, 6, 0, 1], [12, 9, 0, 1]][..])
        );
        assert_eq!(commands[1], Command::Present { texture: 5, screen: 1 });
    }

    #[test]
    fn next_cut_off_command_ends_the_list() {
        let commands: Vec<Command> = Commands(&[COPY, 1]).collect();

        assert!(commands.is_empty());
    }
}
