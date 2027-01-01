//! Служебные проходы: уменьшенные копии, показ на холсте, сведение сглаженной глубины.

use crate::textures::Image;
use std::collections::HashMap;
use wgpu::*;

pub struct Tools {
    color: ShaderModule,
    depth: ShaderModule,
    smooth: Sampler,
    pipelines: HashMap<(&'static str, TextureFormat), RenderPipeline>,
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
        }
    }

    fn pipeline(&mut self, device: &Device, entry: &'static str, format: TextureFormat) -> RenderPipeline {
        let is_depth = entry == "first";
        let module = if is_depth { &self.depth } else { &self.color };
        let create = || {
            let targets = [Some(ColorTargetState::from(format))];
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

    fn cover(device: &Device, encoder: &mut CommandEncoder, pipeline: &RenderPipeline, from: &[BindingResource], to: &TextureView, is_depth: bool) {
        let entries: Vec<BindGroupEntry> =
            from.iter().enumerate().map(|(i, resource)| BindGroupEntry { binding: i as u32, resource: resource.clone() }).collect();
        let bindings =
            device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &entries });
        let color = [Some(RenderPassColorAttachment {
            view: to,
            depth_slice: None,
            resolve_target: None,
            ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store },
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

    pub fn shrink(&mut self, device: &Device, encoder: &mut CommandEncoder, image: &Image) {
        let pipeline = self.pipeline(device, "shrink", image.texture.format());
        for layer in 0..image.texture.depth_or_array_layers() {
            for mip in 1..image.texture.mip_level_count() {
                let (from, to) = (image.target(layer, mip - 1), image.target(layer, mip));
                let from = [BindingResource::TextureView(&from), BindingResource::Sampler(&self.smooth)];
                Self::cover(device, encoder, &pipeline, &from, &to, false);
            }
        }
    }

    pub fn present(&mut self, device: &Device, encoder: &mut CommandEncoder, image: &Image, to: &TextureView, format: TextureFormat) {
        let pipeline = self.pipeline(device, "present", format);
        Self::cover(device, encoder, &pipeline, &[BindingResource::TextureView(&image.view)], to, false);
    }

    pub fn resolve_depth(&mut self, device: &Device, encoder: &mut CommandEncoder, from: &Image, to: &Image) {
        let pipeline = self.pipeline(device, "first", to.texture.format());
        Self::cover(device, encoder, &pipeline, &[BindingResource::TextureView(&from.view)], &to.target(0, 0), true);
    }
}
