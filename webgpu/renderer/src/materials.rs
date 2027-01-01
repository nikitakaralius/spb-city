//! Конвейеры материалов: шейдеры игры, переведённые в WGSL.

use crate::choose::Material;
use crate::geometry::{PLACE_STRIDE, PROP_STRIDE, SURFACE_STRIDE, WALL_STRIDE};
use layout::{FRAME, SAMPLER_CLAMP, SAMPLER_REPEAT, SAMPLER_SHADOW, TEXTURES};
use serde::Deserialize;
use std::collections::HashMap;
use wgpu::*;

pub const DEPTH: TextureFormat = TextureFormat::Depth24Plus;
pub const SHADOW_DEPTH: TextureFormat = TextureFormat::Depth16Unorm;

#[derive(Deserialize)]
pub struct Source {
    pub vertex: String,
    pub fragment: String,
}

pub type Sources = HashMap<String, Source>;

/// Две раскладки привязок: общее на кадр и своё у квартала.
pub struct Layouts {
    pub frame: BindGroupLayout,
    pub tile: BindGroupLayout,
    pipeline: PipelineLayout,
}

const STAGES: ShaderStages = ShaderStages::VERTEX_FRAGMENT;

fn entry(binding: u32, ty: BindingType) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry { binding, visibility: STAGES, ty, count: None }
}

fn texture(kind: &str) -> BindingType {
    BindingType::Texture {
        sample_type: if kind.ends_with("Shadow") { TextureSampleType::Depth } else { TextureSampleType::Float { filterable: true } },
        view_dimension: if kind.ends_with("Array") { TextureViewDimension::D2Array } else { TextureViewDimension::D2 },
        multisampled: false,
    }
}

fn uniform(is_sliding: bool) -> BindingType {
    BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: is_sliding, min_binding_size: None }
}

impl Layouts {
    pub fn new(device: &Device) -> Self {
        let mut entries = vec![entry(0, uniform(true))];
        entries.extend(TEXTURES.iter().enumerate().map(|(i, (_, kind))| entry(i as u32 + 1, texture(kind))));
        entries.push(entry(SAMPLER_REPEAT, BindingType::Sampler(SamplerBindingType::Filtering)));
        entries.push(entry(SAMPLER_CLAMP, BindingType::Sampler(SamplerBindingType::Filtering)));
        entries.push(entry(SAMPLER_SHADOW, BindingType::Sampler(SamplerBindingType::Comparison)));
        let frame = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("frame"), entries: &entries });
        let entries = [entry(0, uniform(false)), entry(1, texture("sampler2D"))];
        let tile = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("tile"), entries: &entries });
        let pipeline = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&frame), Some(&tile)],
            immediate_size: 0,
        });
        Self { frame, tile, pipeline }
    }
}

const WALL: [VertexAttribute; 4] = vertex_attr_array![0 => Sint16x4, 1 => Uint16x4, 2 => Uint8x4, 3 => Uint8x4];
const SURFACE: [VertexAttribute; 4] = vertex_attr_array![0 => Sint16x4, 1 => Sint8x4, 2 => Uint8x4, 3 => Sint16x2];
const PROP: [VertexAttribute; 3] = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4];
const CORNER: [VertexAttribute; 1] = vertex_attr_array![0 => Float32x4];
const PLACE: [VertexAttribute; 2] = vertex_attr_array![3 => Float32x4, 4 => Float32x4];

fn rows(stride: usize, step_mode: VertexStepMode, attributes: &[VertexAttribute]) -> Option<VertexBufferLayout<'_>> {
    Some(VertexBufferLayout { array_stride: stride as u64, step_mode, attributes })
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Color(Material),
    /// глубина ближних стен до основного рисования
    Prepass,
    Shadow(Material),
    Sky,
    Rain,
    Splash,
    Snow,
}

pub struct Materials {
    pipelines: HashMap<Kind, RenderPipeline>,
}

impl Materials {
    pub fn new(device: &Device, layouts: &Layouts, sources: &Sources, color: TextureFormat) -> Self {
        use Material::*;
        let colors = [Wall, WallFar, Cornice, Surface, SurfaceFar, Instanced, Ground, Decal].map(Kind::Color);
        let shadows = [Wall, Cornice, Surface, Instanced, Ground].map(Kind::Shadow);
        let kinds = colors.into_iter().chain(shadows).chain([Kind::Prepass, Kind::Sky, Kind::Rain, Kind::Splash, Kind::Snow]);
        let pipelines = kinds.map(|kind| (kind, create(device, layouts, sources, color, kind))).collect();
        Self { pipelines }
    }

    pub fn get(&self, kind: Kind) -> &RenderPipeline {
        &self.pipelines[&kind]
    }
}

fn name(material: Material) -> &'static str {
    match material {
        Material::Wall => "wall",
        Material::WallFar => "wall-far",
        Material::Cornice => "cornice",
        Material::Surface => "surface",
        Material::SurfaceFar => "surface-far",
        Material::Instanced => "instanced",
        Material::Ground => "ground",
        Material::Decal => "decal",
    }
}

fn create(device: &Device, layouts: &Layouts, sources: &Sources, color: TextureFormat, kind: Kind) -> RenderPipeline {
    let label = match kind {
        Kind::Color(material) => name(material).to_owned(),
        Kind::Shadow(material) => format!("{}-depth", name(material)),
        Kind::Prepass => "wall-depth".to_owned(),
        Kind::Sky => "sky".to_owned(),
        Kind::Rain => "rain".to_owned(),
        Kind::Splash => "splash".to_owned(),
        Kind::Snow => "snow".to_owned(),
    };
    let source = &sources[&label];
    let module =
        |text: &str| device.create_shader_module(ShaderModuleDescriptor { label: Some(&label), source: ShaderSource::Wgsl(text.into()) });
    let (vertex, fragment) = (module(&source.vertex), module(&source.fragment));
    let buffers = match kind {
        Kind::Sky => vec![rows(12, VertexStepMode::Vertex, &PROP[..1])],
        Kind::Snow => vec![rows(12, VertexStepMode::Instance, &PROP[..1])],
        Kind::Rain | Kind::Splash => vec![rows(16, VertexStepMode::Vertex, &CORNER)],
        Kind::Prepass
        | Kind::Shadow(Material::Wall | Material::Cornice)
        | Kind::Color(Material::Wall | Material::WallFar | Material::Cornice) => {
            vec![rows(WALL_STRIDE, VertexStepMode::Instance, &WALL)]
        }
        Kind::Shadow(Material::Instanced) | Kind::Color(Material::Instanced) => {
            vec![rows(PROP_STRIDE, VertexStepMode::Vertex, &PROP), rows(PLACE_STRIDE, VertexStepMode::Instance, &PLACE)]
        }
        _ => vec![rows(SURFACE_STRIDE, VertexStepMode::Vertex, &SURFACE)],
    };
    let is_clear = matches!(kind, Kind::Color(Material::Decal) | Kind::Rain | Kind::Splash | Kind::Snow);
    let topology = if kind == Kind::Snow { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList };
    let target = ColorTargetState {
        format: color,
        blend: is_clear.then_some(BlendState::ALPHA_BLENDING),
        write_mask: if kind == Kind::Prepass { ColorWrites::empty() } else { ColorWrites::ALL },
    };
    let targets = [Some(target)];
    let is_shadow = matches!(kind, Kind::Shadow(_));
    let bias = if kind == Kind::Prepass { DepthBiasState { constant: 1, slope_scale: 1., clamp: 0. } } else { DepthBiasState::default() };
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(&label),
        layout: Some(&layouts.pipeline),
        vertex: VertexState { module: &vertex, entry_point: None, compilation_options: Default::default(), buffers: &buffers },
        primitive: PrimitiveState { topology, ..Default::default() },
        depth_stencil: Some(DepthStencilState {
            format: if is_shadow { SHADOW_DEPTH } else { DEPTH },
            depth_write_enabled: Some(!is_clear && kind != Kind::Sky),
            depth_compare: Some(CompareFunction::LessEqual),
            stencil: StencilState::default(),
            bias,
        }),
        multisample: MultisampleState::default(),
        fragment: Some(FragmentState {
            module: &fragment,
            entry_point: None,
            compilation_options: Default::default(),
            targets: if is_shadow { &[] } else { &targets },
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Буфер кадра: числа, снятые из игры, в порядке, которого ждут шейдеры.
pub fn frame_numbers(captured: &HashMap<String, Vec<f32>>) -> Vec<f32> {
    let mut numbers = vec![0.; layout::size()];
    for (name, _) in FRAME {
        let name = name.split('[').next().unwrap();
        if let (Some(values), Some(at)) = (captured.get(name), layout::offset(name)) {
            numbers[at..at + values.len()].copy_from_slice(values);
        }
    }
    numbers[layout::offset("uMat").unwrap()..][..16].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array());
    numbers
}
