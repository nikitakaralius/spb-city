//! Фонари: пятна света вокруг смотрящего одной картой и ближние фонари для отражений на мокрой земле.

use crate::materials::Sources;
use crate::textures;
use glam::{DVec2, Vec2};
use layout::LIGHT_MAP;
use wgpu::*;

const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// Сколько метров накрывает карта.
pub const REACH: f32 = 1024.;
/// Насколько надо отойти, чтобы карту перерисовали, м.
const PATIENCE: f64 = 60.;
const POINT_STRIDE: usize = 16;

/// Пятно света: место в осях мира, вид и размер витрины.
pub type Spot = [f32; 4];
/// Фонарь: x и z в осях мира, высота, цвет.
pub type Lamp = [f32; 4];

pub struct LightMap {
    pub view: TextureView,
    pipeline: RenderPipeline,
    points: Buffer,
    drawn_at: Option<DVec2>,
}

impl LightMap {
    pub fn new(device: &Device, sources: &Sources, limit: usize) -> Self {
        let points = device.create_buffer(&BufferDescriptor {
            label: Some("lights"),
            size: (limit.max(1) * POINT_STRIDE) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let view = textures::target(device, LIGHT_MAP, LIGHT_MAP, FORMAT).create_view(&Default::default());
        Self { view, pipeline: pipeline(device, sources), points, drawn_at: None }
    }

    /// Погода сменилась: пятна другие.
    pub fn forget(&mut self) {
        self.drawn_at = None;
    }

    /// Перерисовывает карту, если смотрящий ушёл, и возвращает её угол в осях мира.
    pub fn follow(&mut self, queue: &Queue, encoder: &mut CommandEncoder, place: DVec2, spots: &[Spot]) -> Vec2 {
        let center = match self.drawn_at {
            Some(center) if center.distance(place) < PATIENCE => center,
            _ => {
                self.draw(queue, encoder, place, spots);
                place
            }
        };
        self.drawn_at = Some(center);
        corner(center)
    }

    fn draw(&self, queue: &Queue, encoder: &mut CommandEncoder, place: DVec2, spots: &[Spot]) {
        let points = on_map(place, spots);
        queue.write_buffer(&self.points, 0, bytemuck::cast_slice(&points));
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("lights"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.points.slice(..));
        pass.draw(0..4, 0..points.len() as u32);
    }
}

fn corner(center: DVec2) -> Vec2 {
    Vec2::new(center.x as f32, -center.y as f32) - REACH / 2.
}

/// Пятна, которые попадают на карту, в её осях от -1 до 1.
fn on_map(place: DVec2, spots: &[Spot]) -> Vec<Spot> {
    let corner = corner(place);
    let moved = spots.iter().map(|[x, z, kind, size]| {
        let at = (Vec2::new(*x, *z) - corner) / REACH * 2. - 1.;
        [at.x, at.y, *kind, *size]
    });
    moved.filter(|[x, y, ..]| x.abs().max(y.abs()) < 1.05).collect()
}

/// Десять фонарей, чьи полосы видны на мокрой земле: ближние, а из равных те, что впереди.
pub fn nearest(lamps: &[Lamp], place: DVec2, yaw: f32) -> [Lamp; 10] {
    let eye = Vec2::new(place.x as f32, -place.y as f32);
    let ahead = Vec2::new(yaw.sin(), -yaw.cos());
    let mut scored: Vec<(f32, Lamp)> = lamps
        .iter()
        .map(|lamp| (Vec2::new(lamp[0], lamp[1]) - eye, lamp))
        .filter(|(way, _)| way.length() <= 130.)
        .map(|(way, lamp)| (way.length() - way.dot(ahead) * 0.6, *lamp))
        .collect();
    scored.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    let mut found = [[100_000., 100_000., 5., 0.]; 10];
    for (slot, (_, lamp)) in found.iter_mut().zip(scored) {
        *slot = lamp;
    }
    found
}

fn pipeline(device: &Device, sources: &Sources) -> RenderPipeline {
    let source = &sources["lamp-glow"];
    let module =
        |text: &str| device.create_shader_module(ShaderModuleDescriptor { label: Some("lights"), source: ShaderSource::Wgsl(text.into()) });
    let (vertex, fragment) = (module(&source.vertex), module(&source.fragment));
    let add = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
    let points = VertexBufferLayout {
        array_stride: POINT_STRIDE as u64,
        step_mode: VertexStepMode::Instance,
        attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32],
    };
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("lights"),
        layout: None,
        vertex: VertexState { module: &vertex, entry_point: None, compilation_options: Default::default(), buffers: &[Some(points)] },
        primitive: PrimitiveState { topology: PrimitiveTopology::TriangleStrip, ..Default::default() },
        depth_stencil: None,
        multisample: MultisampleState::default(),
        fragment: Some(FragmentState {
            module: &fragment,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                format: FORMAT,
                blend: Some(BlendState { color: add, alpha: add }),
                write_mask: ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_map_spot_under_the_viewer_lands_in_the_middle() {
        let points = on_map(DVec2::new(300., -349.), &[[300., 349., 1., 0.]]);

        assert_eq!(points, [[0., 0., 1., 0.]]);
    }

    #[test]
    fn on_map_far_spot_is_dropped() {
        let points = on_map(DVec2::ZERO, &[[900., 0., 1., 0.]]);

        assert!(points.is_empty());
    }

    #[test]
    fn nearest_equal_distance_prefers_the_lamp_ahead() {
        let (behind, ahead) = ([0., 20., 8., 0.], [0., -20., 8., 0.]);

        let found = nearest(&[behind, ahead], DVec2::ZERO, 0.);

        assert_eq!(found[..2], [ahead, behind]);
    }

    #[test]
    fn nearest_far_lamp_leaves_the_slot_empty() {
        let found = nearest(&[[200., 0., 8., 0.]], DVec2::ZERO, 0.);

        assert_eq!(found[0][0], 100_000.);
    }
}
