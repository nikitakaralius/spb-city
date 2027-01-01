//! Конвейеры: программа, раскладка вершин, смешивание и глубина.

use serde::Deserialize;
use std::collections::HashMap;
use wgpu::*;

#[derive(Deserialize)]
pub struct Texture {
    /// sampler2D, sampler2DShadow, sampler2DArray, sampler3D
    kind: String,
    /// привязка картинки; привязка её сэмплера на единицу больше
    pub binding: u32,
    in_vertex: bool,
    in_fragment: bool,
}

impl Texture {
    fn stages(&self) -> ShaderStages {
        let mut stages = ShaderStages::empty();
        stages.set(ShaderStages::VERTEX, self.in_vertex);
        stages.set(ShaderStages::FRAGMENT, self.in_fragment);
        stages
    }
}

/// Пара шейдеров на WGSL и данные, которые им нужны.
#[derive(Deserialize)]
pub struct About {
    vertex: String,
    fragment: String,
    own_size: u32,
    textures: Vec<Texture>,
    is_points: bool,
}

pub struct Program {
    vertex: ShaderModule,
    fragment: ShaderModule,
    /// размер своих чисел материала и сетки, в числах по 4 байта
    pub own_size: u32,
    pub textures: Vec<Texture>,
    /// рисует точки: каждая точка это квадрат из четырёх вершин
    is_points: bool,
}

impl Program {
    pub fn new(device: &Device, about: About) -> Self {
        let module =
            |text: String| device.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(text.into()) });
        let About { vertex, fragment, own_size, textures, is_points } = about;
        Self { vertex: module(vertex), fragment: module(fragment), own_size, textures, is_points }
    }
}

#[derive(Deserialize)]
pub struct Rows {
    stride: u64,
    step: VertexStepMode,
    attributes: Vec<VertexAttribute>,
}

#[derive(Deserialize)]
pub struct Depth {
    format: TextureFormat,
    write: bool,
    compare: CompareFunction,
    bias: i32,
    slope: f32,
}

#[derive(Deserialize)]
pub struct State {
    pub program: u32,
    /// по букве на текстуру: f сглаживается, n не сглаживается, d сравнивает глубину
    pub textures: String,
    rows: Vec<Rows>,
    color: Option<TextureFormat>,
    blend: Option<BlendState>,
    #[serde(rename = "writesColor")]
    writes_color: bool,
    depth: Option<Depth>,
    samples: u32,
    cull: Option<Face>,
    /// сетка вывернута матрицей наизнанку
    mirrored: bool,
}

pub struct Layouts {
    pub shared: BindGroupLayout,
    pub own: BindGroupLayout,
    textures: HashMap<String, BindGroupLayout>,
}

fn numbers(device: &Device, label: &str) -> BindGroupLayout {
    let ty = BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None };
    let entries = [BindGroupLayoutEntry { binding: 0, visibility: ShaderStages::VERTEX_FRAGMENT, ty, count: None }];
    device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
}

fn image(kind: &str, class: char) -> BindingType {
    BindingType::Texture {
        sample_type: match class {
            'd' => TextureSampleType::Depth,
            'n' => TextureSampleType::Float { filterable: false },
            _ => TextureSampleType::Float { filterable: true },
        },
        view_dimension: match kind {
            "sampler2DArray" => TextureViewDimension::D2Array,
            "sampler3D" => TextureViewDimension::D3,
            _ => TextureViewDimension::D2,
        },
        multisampled: false,
    }
}

fn sampler(class: char) -> BindingType {
    BindingType::Sampler(match class {
        'd' => SamplerBindingType::Comparison,
        'n' => SamplerBindingType::NonFiltering,
        _ => SamplerBindingType::Filtering,
    })
}

impl Layouts {
    pub fn new(device: &Device) -> Self {
        Self { shared: numbers(device, "shared"), own: numbers(device, "own"), textures: HashMap::new() }
    }

    pub fn textures(&mut self, device: &Device, program: &Program, classes: &str) -> &BindGroupLayout {
        let parts = program.textures.iter().zip(classes.chars());
        let key = parts.clone().map(|(texture, class)| format!("{}{class}{:?}", texture.kind, texture.stages().bits())).collect();
        self.textures.entry(key).or_insert_with(|| {
            let entries: Vec<BindGroupLayoutEntry> = parts
                .flat_map(|(texture, class)| {
                    [(texture.binding, image(&texture.kind, class)), (texture.binding + 1, sampler(class))]
                        .map(|(binding, ty)| BindGroupLayoutEntry { binding, visibility: texture.stages(), ty, count: None })
                })
                .collect();
            device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("textures"), entries: &entries })
        })
    }

    pub fn pipeline(&mut self, device: &Device, program: &Program, state: &State) -> RenderPipeline {
        let textures = self.textures(device, program, &state.textures).clone();
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&self.shared), Some(&self.own), Some(&textures)],
            immediate_size: 0,
        });
        let buffers: Vec<Option<VertexBufferLayout>> = state
            .rows
            .iter()
            .map(|rows| Some(VertexBufferLayout { array_stride: rows.stride, step_mode: rows.step, attributes: &rows.attributes }))
            .collect();
        let write_mask = if state.writes_color { ColorWrites::ALL } else { ColorWrites::empty() };
        let targets: Vec<Option<ColorTargetState>> =
            state.color.iter().map(|&format| Some(ColorTargetState { format, blend: state.blend, write_mask })).collect();
        let topology = if program.is_points { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList };
        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: VertexState { module: &program.vertex, entry_point: None, compilation_options: Default::default(), buffers: &buffers },
            // картинка в памяти перевёрнута, поэтому лицом к нам обход по часовой стрелке
            primitive: PrimitiveState {
                topology,
                front_face: if state.mirrored { FrontFace::Ccw } else { FrontFace::Cw },
                cull_mode: state.cull,
                ..Default::default()
            },
            depth_stencil: state.depth.as_ref().map(|depth| DepthStencilState {
                format: depth.format,
                depth_write_enabled: Some(depth.write),
                depth_compare: Some(depth.compare),
                stencil: StencilState::default(),
                bias: DepthBiasState { constant: depth.bias, slope_scale: depth.slope, clamp: 0. },
            }),
            multisample: MultisampleState { count: state.samples, ..Default::default() },
            fragment: Some(FragmentState {
                module: &program.fragment,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}
