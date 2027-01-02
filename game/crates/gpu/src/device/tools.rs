//! Служебные проходы: уменьшенные копии, показ в окне, сведение сглаженной глубины.

use super::{Image, Rect};
use std::collections::HashMap;
use wgpu::*;

/// Что делать с картинкой перед служебным проходом.
#[derive(Clone, Copy)]
enum Load {
    Clear,
    Keep,
    /// проход пишет не цвет, а глубину
    Depth,
}

pub struct Tools {
    color: ShaderModule,
    depth: ShaderModule,
    smooth: Sampler,
    pipelines: HashMap<(&'static str, TextureFormat), RenderPipeline>,
    fills: HashMap<(TextureFormat, Option<TextureFormat>), RenderPipeline>,
}

impl Tools {
    pub fn new(device: &Device) -> Self {
        Self {
            color: device.create_shader_module(include_wgsl!("tools.wgsl")),
            depth: device.create_shader_module(include_wgsl!("tools_depth.wgsl")),
            smooth: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..Default::default()
            }),
            pipelines: HashMap::new(),
            fills: HashMap::new(),
        }
    }

    fn pipeline(&mut self, device: &Device, entry: &'static str, format: TextureFormat) -> RenderPipeline {
        let is_depth = entry == "first";
        let module = if is_depth { &self.depth } else { &self.color };
        let create = || {
            let blend = (entry == "lay_over").then_some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
            let targets = [Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })];
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: VertexState { module, entry_point: Some("cover"), compilation_options: Default::default(), buffers: &[] },
                primitive: PrimitiveState::default(),
                depth_stencil: is_depth.then(|| DepthStencilState {
                    format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(CompareFunction::Always),
                    stencil: StencilState::default(),
                    bias: DepthBiasState::default(),
                }),
                multisample: MultisampleState::default(),
                fragment: Some(FragmentState {
                    module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: if is_depth { &[] } else { &targets },
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        self.pipelines.entry((entry, format)).or_insert_with(create).clone()
    }

    fn cover(
        device: &Device,
        encoder: &mut CommandEncoder,
        pipeline: &RenderPipeline,
        from: &[BindingResource],
        to: &TextureView,
        load: Load,
    ) {
        let is_depth = matches!(load, Load::Depth);
        let entries: Vec<BindGroupEntry> =
            from.iter().enumerate().map(|(i, resource)| BindGroupEntry { binding: i as u32, resource: resource.clone() }).collect();
        let bindings =
            device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &entries });
        let color = [Some(RenderPassColorAttachment {
            view: to,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: if matches!(load, Load::Keep) { LoadOp::Load } else { LoadOp::Clear(Color::BLACK) },
                store: StoreOp::Store,
            },
        })];
        let depth = RenderPassDepthStencilAttachment {
            view: to,
            depth_ops: Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Store }),
            stencil_ops: None,
        };
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: if is_depth { &[] } else { &color },
            depth_stencil_attachment: is_depth.then_some(depth),
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bindings, &[]);
        pass.draw(0..3, 0..1);
    }

    pub fn shrink(&mut self, device: &Device, encoder: &mut CommandEncoder, image: &Image, layer: Option<u32>) {
        let pipeline = self.pipeline(device, "shrink", image.format);
        for layer in layer.map_or(0..image.raw.depth_or_array_layers(), |layer| layer..layer + 1) {
            for mip in 1..image.raw.mip_level_count() {
                let (from, to) = (image.target(layer, mip - 1), image.target(layer, mip));
                let from = [BindingResource::TextureView(&from), BindingResource::Sampler(&self.smooth)];
                Self::cover(device, encoder, &pipeline, &from, &to, Load::Clear);
            }
        }
    }

    /// Показывает кадр. Размеры могут не совпадать с окном.
    pub fn present(
        &mut self,
        device: &Device,
        encoder: &mut CommandEncoder,
        image: &Image,
        to: &TextureView,
        size: (u32, u32),
        format: TextureFormat,
    ) {
        let entry = if (image.raw.width(), image.raw.height()) == size { "present" } else { "present_scaled" };
        let pipeline = self.pipeline(device, entry, format);
        let smooth = self.smooth.clone();
        let from = [BindingResource::TextureView(&image.view), BindingResource::Sampler(&smooth)];
        Self::cover(device, encoder, &pipeline, &from[..if entry == "present" { 1 } else { 2 }], to, Load::Clear);
    }

    /// Кладёт прозрачную картинку поверх показанного кадра.
    pub fn lay_over(&mut self, device: &Device, encoder: &mut CommandEncoder, image: &Image, to: &TextureView, format: TextureFormat) {
        let pipeline = self.pipeline(device, "lay_over", format);
        let smooth = self.smooth.clone();
        let from = [BindingResource::TextureView(&image.view), BindingResource::Sampler(&smooth)];
        Self::cover(device, encoder, &pipeline, &from, to, Load::Keep);
    }

    pub fn resolve_depth(&mut self, device: &Device, encoder: &mut CommandEncoder, from: &Image, to: &Image) {
        let pipeline = self.pipeline(device, "first", to.format);
        Self::cover(device, encoder, &pipeline, &[BindingResource::TextureView(&from.view)], &to.target(0, 0), Load::Depth);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill(
        &mut self,
        device: &Device,
        encoder: &mut CommandEncoder,
        color: &Image,
        layer: u32,
        depth: Option<&Image>,
        background: [f64; 4],
        rect: Rect,
    ) {
        let formats = (color.format, depth.map(|depth| depth.format));
        let module = &self.color;
        let pipeline = self.fills.entry(formats).or_insert_with(|| {
            let blend = BlendComponent { src_factor: BlendFactor::Constant, dst_factor: BlendFactor::Zero, operation: BlendOperation::Add };
            let target = ColorTargetState {
                format: formats.0,
                blend: Some(BlendState { color: blend, alpha: blend }),
                write_mask: ColorWrites::ALL,
            };
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("fill"),
                layout: None,
                vertex: VertexState { module, entry_point: Some("far"), compilation_options: Default::default(), buffers: &[] },
                primitive: PrimitiveState::default(),
                depth_stencil: formats.1.map(|format| DepthStencilState {
                    format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(CompareFunction::Always),
                    stencil: StencilState::default(),
                    bias: DepthBiasState::default(),
                }),
                multisample: MultisampleState::default(),
                fragment: Some(FragmentState {
                    module,
                    entry_point: Some("white"),
                    compilation_options: Default::default(),
                    targets: &[Some(target)],
                }),
                multiview_mask: None,
                cache: None,
            })
        });
        let farthest = depth.map_or(1, |depth| depth.farthest() as u32);
        let (view, depth) = (color.target(layer, 0), depth.map(|depth| depth.target(0, 0)));
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &view,
                depth_slice: color.slice(layer),
                resolve_target: None,
                ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
            })],
            depth_stencil_attachment: depth.as_ref().map(|view| RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(Operations { load: LoadOp::Load, store: StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let [r, g, b, a] = background;
        pass.set_pipeline(pipeline);
        pass.set_blend_constant(Color { r, g, b, a });
        pass.set_scissor_rect(rect.x, rect.y, rect.width, rect.height);
        // номер экземпляра и есть глубина заливки
        pass.draw(0..3, farthest..farthest + 1);
    }
}
