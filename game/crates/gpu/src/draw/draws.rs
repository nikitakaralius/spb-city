//! Помнит подготовленные рисования: город стоит на месте, и собирать их каждый кадр заново незачем.

use super::buffers::{self, Layout};
use super::recorder::Recorder;
use super::slicing::{Kind, Place, Sliced};
use crate::device::{Bindings, Class, DrawBuffers, GpuBuffer, Picture, PipelineId, ProgramId, State};
use crate::scene::{Buffer, Geometry, MaterialKey, TextureKey, Uniform, UniformValue};
use crate::wgsl::Field;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Материал, приготовленный к одному проходу: конвейер, картинки и числа. Копия это та же запись.
#[derive(Clone)]
pub struct Use(pub Rc<RefCell<UseState>>);

impl std::fmt::Debug for Use {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Use({})", self.0.borrow().program)
    }
}

pub struct UseState {
    pub program: ProgramId,
    pub layout: u32,
    pub is_soft: bool,
    /// что лежит в строках сетки, если её можно резать
    pub kind: Option<Kind>,
    /// проход, для которого это верно
    pub pass: u32,
    /// отправка, в которой записаны общие числа
    pub turn: Option<u32>,
    pub state: Option<State>,
    pub pipeline: Option<PipelineId>,
    /// тот же конвейер для вывернутых сеток
    pub mirrored: Option<PipelineId>,
    pub classes: Vec<Class>,
    /// что и как читают шейдеры
    pub pictures: Vec<Picture>,
    pub groups: HashMap<Vec<Picture>, Rc<Bindings>>,
    pub bindings: Option<Rc<Bindings>>,
    /// числа материала в буфере, None пока не записаны
    pub own: Option<usize>,
    pub shared: usize,
    pub values: Values,
}

/// Значения материала, найденные по именам из шейдера.
#[derive(Clone, Default)]
pub struct Values {
    /// для какого набора это верно
    pub turn: u32,
    pub own: Vec<(Field, Option<Uniform>)>,
    pub textures: Vec<Option<Uniform>>,
    /// общие значения, которые материал подменил своими
    pub overrides: Vec<(Field, Uniform)>,
    /// место матрицы узла среди своих чисел
    pub matrix: Option<usize>,
    /// сдвиг и масштаб сетки, если их задаёт материал
    pub place: Option<Place>,
}

impl Values {
    pub fn texture(&self, index: usize) -> Option<TextureKey> {
        match &*self.textures[index].as_ref()?.read() {
            UniformValue::Texture(key) => *key,
            _ => None,
        }
    }
}

/// Чем одно рисование отличается от соседних: меняется, только когда игра поменяла саму сетку.
pub struct Prepared {
    pub buffers: Rc<DrawBuffers>,
    /// откуда буферы взяты, None у постоянного нуля
    sources: Vec<Option<Buffer>>,
    index: Option<Buffer>,
    /// шаг строк и по экземплярам ли они: по ним точки сдвигаются к своему началу
    pub strides: Vec<(u32, bool)>,
    /// на сколько вершин и экземпляров хватает буферов
    pub vertices: usize,
    pub instances: usize,
}

/// Сетка вместе с одним из своих материалов.
pub struct Pair {
    pub material: MaterialKey,
    pub used: Use,
    pub version: u32,
    pub prepared: Option<Rc<Prepared>>,
}

/// Всё, что известно о сетке.
pub struct Known {
    pub shape: u32,
    pub layout: Rc<Layout>,
    pub sliced: Option<Sliced>,
    pub pairs: Vec<Pair>,
}

impl std::fmt::Debug for Known {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Known({:?})", self.layout)
    }
}

/// Материалов у сетки немного: полный, упрощённый, тень, отражение. Больше значит, что старые уже не нужны.
const PAIRS: usize = 8;

impl Known {
    pub fn add(&mut self, pair: Pair) -> usize {
        if self.pairs.len() == PAIRS {
            self.pairs.remove(0);
        }
        self.pairs.push(pair);
        self.pairs.len() - 1
    }
}

fn is_same(buffer: &Buffer, stored: &Rc<GpuBuffer>) -> bool {
    let data = buffer.data();
    stored.version.get() == data.version && data.stored.as_ref().is_some_and(|known| Rc::ptr_eq(known, stored))
}

impl Prepared {
    /// Буферы всё ещё свежие.
    pub fn is_fresh(&self, geometry: &Geometry) -> bool {
        if self.index.as_ref() != geometry.index() {
            return false;
        }
        let index = self.index.iter().zip(&self.buffers.index);
        let rows = self.sources.iter().zip(&self.buffers.rows).filter_map(|(source, stored)| Some((source.as_ref()?, stored)));
        index.chain(rows).all(|(source, stored)| is_same(source, stored))
    }

    pub fn make(recorder: &mut Recorder, program: ProgramId, layout: &Layout, geometry: &Geometry, zero: &Rc<GpuBuffer>) -> Self {
        let program = Rc::clone(&recorder.gpu.pipelines.programs[program]);
        let (mut rows, mut sources, mut strides) = (Vec::new(), Vec::new(), Vec::new());
        let (mut vertices, mut instances) = (usize::MAX, usize::MAX);
        for name in &program.row_names {
            let found = name.as_ref().and_then(|name| Some((layout.column(name)?, geometry.get(name)?)));
            let Some((column, attribute)) = found else {
                rows.push(Rc::clone(zero));
                sources.push(None);
                strides.push((0, false));
                continue;
            };
            rows.push(buffers::store(recorder, &attribute.buffer, false, attribute.size, attribute.is_normalized));
            sources.push(Some(attribute.buffer.clone()));
            strides.push((column.stride as u32, column.is_instanced));
            let limit = if column.is_instanced { &mut instances } else { &mut vertices };
            *limit = attribute.count().min(*limit);
        }
        let index = geometry.index().cloned();
        let is_wide_index = index.as_ref().is_some_and(|index| index.data().numbers.width() == 4);
        let stored = index.as_ref().map(|index| buffers::store(recorder, index, true, 1, false));
        Self { buffers: Rc::new(DrawBuffers { rows, index: stored, is_wide_index }), sources, index, strides, vertices, instances }
    }
}
