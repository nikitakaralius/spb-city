//! Программы из пар шейдеров: один раз собранное больше не собирается.

use super::buffers::{Column, Layout};
use crate::device::{Gpu, Program, ProgramId, Row};
use crate::scene::Material;
use crate::wgsl::{Field, Input, Integer, ShaderTexts, compose_shaders};
use std::collections::HashMap;
use std::rc::Rc;
use wgpu::{VertexAttribute, VertexFormat, VertexStepMode};

/// Собирает строки вершин: столбцы из одного буфера подключаются вместе. Чего у сетки нет, читается нулём.
/// Точка рисуется квадратом: её данные общие для четырёх углов, а данные экземпляра общие для всех точек вызова.
fn arrange_rows(attributes: &[Input], layout: &Layout, is_points: bool) -> (Vec<Row>, Vec<Option<String>>) {
    let mut rows: Vec<Row> = Vec::new();
    let mut names: Vec<Option<String>> = Vec::new();
    let mut sources: Vec<Option<usize>> = Vec::new();
    for Input { name, location, .. } in attributes {
        let column = layout.column(name);
        let source = column.map(|column| column.source);
        let format = column.map_or(VertexFormat::Float32x4, |column| column.format);
        let attribute = VertexAttribute { format, offset: column.map_or(0, |column| column.offset), shader_location: *location };
        if let Some(same) = sources.iter().position(|known| *known == source) {
            rows[same].attributes.push(attribute);
            continue;
        }
        let is_instanced = column.is_some_and(|column| column.is_instanced);
        rows.push(Row {
            stride: column.filter(|_| !(is_points && is_instanced)).map_or(0, |column| column.stride),
            step: if is_points || is_instanced { VertexStepMode::Instance } else { VertexStepMode::Vertex },
            attributes: vec![attribute],
        });
        names.push(column.map(|column| column.name.clone()));
        sources.push(source);
    }
    (rows, names)
}

type Key = (Rc<str>, Rc<str>, bool, u32);

pub struct Programs {
    texts: ShaderTexts,
    known: HashMap<(u32, u32, bool, u32), Option<ProgramId>>,
    /// тексты длинные, в ключах вместо них номера
    ids: HashMap<Rc<str>, u32>,
    shared: Vec<Field>,
}

impl Programs {
    pub fn new(shared: Vec<Field>) -> Self {
        Self { texts: ShaderTexts::default(), known: HashMap::new(), ids: HashMap::new(), shared }
    }

    fn id_of(&mut self, text: &Rc<str>) -> u32 {
        if let Some(&id) = self.ids.get(text) {
            return id;
        }
        let id = self.ids.len() as u32;
        self.ids.insert(Rc::clone(text), id);
        id
    }

    fn build(&mut self, gpu: &mut Gpu, (vertex, fragment, is_soft, _): Key, layout: &Layout) -> Result<ProgramId, String> {
        let (vertex, fragment) = (self.texts.read(&vertex)?, self.texts.read(&fragment)?);
        let integer = |Column { name, integer, .. }: &Column| integer.map(|integer| (name.clone(), integer));
        let integers: HashMap<String, Integer> = layout.columns.iter().filter_map(integer).collect();
        let shaders = compose_shaders(&vertex, &fragment, &self.shared, &integers, is_soft)?;
        let (rows, names) = arrange_rows(&shaders.attributes, layout, shaders.is_points);
        Ok(gpu.pipelines.add_program(Program::new(shaders, rows, names)))
    }

    /// Разбирает тексты заранее: потом программа собирается быстро.
    pub fn warm(&mut self, material: &Material) -> Result<(), String> {
        self.texts.read(material.vertex())?;
        self.texts.read(material.fragment())?;
        Ok(())
    }

    /// None: не собралась, причина уже записана.
    pub fn program_for(&mut self, gpu: &mut Gpu, material: &Material, layout: &Layout, is_soft: bool) -> Option<ProgramId> {
        let key = (self.id_of(material.vertex()), self.id_of(material.fragment()), is_soft, layout.id);
        if let Some(&known) = self.known.get(&key) {
            return known;
        }
        let built = self.build(gpu, (Rc::clone(material.vertex()), Rc::clone(material.fragment()), is_soft, layout.id), layout);
        let program = built.map_err(|error| gpu.complaints.add(format!("Шейдер не собрался: {error}"))).ok();
        self.known.insert(key, program);
        program
    }

    pub fn count(&self) -> usize {
        self.known.values().flatten().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_attributes() -> Vec<Input> {
        ["position", "iT", "missing"]
            .iter()
            .enumerate()
            .map(|(location, name)| Input { name: (*name).into(), kind: None, location: location as u32 })
            .collect()
    }

    fn create_layout(second: Column) -> Layout {
        let first = Column {
            name: "position".into(),
            format: VertexFormat::Float32x3,
            offset: 0,
            stride: 24,
            is_instanced: false,
            source: 0,
            integer: None,
        };
        Layout { id: 1, columns: vec![first, second] }
    }

    fn create_second() -> Column {
        Column { name: "iT".into(), format: VertexFormat::Float32x3, offset: 0, stride: 16, is_instanced: true, source: 1, integer: None }
    }

    fn steps(rows: &[Row]) -> Vec<(u64, VertexStepMode)> {
        rows.iter().map(|row| (row.stride, row.step)).collect()
    }

    #[test]
    fn arrange_rows_mesh_steps_by_vertex_and_instance() {
        // Arrange: сетка с данными экземпляра и без одного столбца
        let layout = create_layout(create_second());

        // Act
        let (rows, names) = arrange_rows(&create_attributes(), &layout, false);

        // Assert
        assert_eq!(steps(&rows), [(24, VertexStepMode::Vertex), (16, VertexStepMode::Instance), (0, VertexStepMode::Vertex)]);
        assert_eq!(names, [Some("position".into()), Some("iT".into()), None]);
    }

    #[test]
    fn arrange_rows_points_share_data_between_corners() {
        // Arrange: те же столбцы, но рисуются точки
        let layout = create_layout(create_second());

        // Act
        let (rows, _) = arrange_rows(&create_attributes(), &layout, true);

        // Assert
        assert_eq!(steps(&rows), [(24, VertexStepMode::Instance), (0, VertexStepMode::Instance), (0, VertexStepMode::Instance)]);
    }

    #[test]
    fn arrange_rows_same_source_uses_one_buffer() {
        // Arrange
        let layout = create_layout(Column { offset: 12, source: 0, stride: 24, is_instanced: false, ..create_second() });

        // Act
        let (rows, _) = arrange_rows(&create_attributes()[..2], &layout, false);

        // Assert
        let offsets: Vec<u64> = rows[0].attributes.iter().map(|attribute| attribute.offset).collect();
        assert_eq!((rows.len(), offsets), (1, vec![0, 12]));
    }
}
