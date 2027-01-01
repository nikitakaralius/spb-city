//! Рисует кусок города: карты теней, сцена, вывод на экран.

use crate::choose::{Chooser, Draw, Material, Pass, Viewer};
use crate::city::{City, Grade, Mood, Picture};
use crate::clusters::Clusters;
use crate::cornices::NearCornices;
use crate::culling::{Batch, Culling};
use crate::geometry::{Geometry, WALL_STRIDE};
use crate::lights::{self, Lamp, LightMap, Spot};
use crate::materials::{DEPTH, Kind, Layouts, Materials, SHADOW_DEPTH, Sources, frame_numbers};
use crate::shadows::{self, Cascade};
use crate::textures;
use crate::view::{Frustum, View};
use crate::weather::{Amounts, Weather};
use glam::{DVec2, Mat4, Vec3};
use layout::{SAMPLER_CLAMP, SAMPLER_REPEAT, SAMPLER_SHADOW, TEXTURES};
use std::collections::HashMap;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::*;

/// Буфер кадра держит четыре набора чисел: сцена и три карты теней.
const PASSES: u64 = 4;

/// Сколько нарисовано за кадр.
#[derive(Default, Clone, Copy, Debug)]
pub struct Counts {
    pub draws: u32,
    pub triangles: u32,
    pub shadow_triangles: u32,
}

#[derive(Clone, Copy)]
pub struct Shot {
    pub x: f64,
    pub y: f64,
    pub height: f32,
    pub yaw: f32,
    pub pitch: f32,
}

/// Какие части кадра рисовать: замер гоняет их по отдельности.
#[derive(Clone, Copy, PartialEq)]
pub enum Work {
    /// весь кадр, а карты теней только когда камера ушла
    Frame,
    Scene,
    Shadows,
}

struct Targets {
    width: u32,
    height: u32,
    color: TextureView,
    depth: TextureView,
    present: BindGroup,
}

struct Buffers {
    indices: Buffer,
    walls: Buffer,
    cornices: Buffer,
    surfaces: Buffer,
    props: Buffer,
    places: Buffer,
    sky: Buffer,
    frame: Buffer,
    grade: Buffer,
}

/// Ночной свет: пятна по временам года и фонари.
struct Lamps {
    summer: Vec<Spot>,
    winter: Vec<Spot>,
    all: Vec<Lamp>,
}

pub struct Renderer {
    pub device: Device,
    pub queue: Queue,
    city: City,
    geometry: Geometry,
    cornices: NearCornices,
    materials: Materials,
    buffers: Buffers,
    numbers: Vec<f32>,
    mood: usize,
    /// секунды с включения погоды: от них идут рябь, капли и снег
    time: f32,
    lamps: Lamps,
    light_map: LightMap,
    weather: Weather,
    layouts: Layouts,
    views: FrameViews,
    stride: u64,
    scene_group: BindGroup,
    shadow_group: BindGroup,
    tile_groups: Vec<BindGroup>,
    shadow_maps: [TextureView; 3],
    cascades: [Option<Cascade>; 3],
    present: RenderPipeline,
    present_layout: BindGroupLayout,
    targets: Targets,
    color: TextureFormat,
    culling: Culling,
    /// отсекать невидимое на видеокарте
    pub is_culling: bool,
}

impl Renderer {
    pub fn new(device: Device, queue: Queue, city: City, sources: &Sources, output: TextureFormat, size: (u32, u32)) -> Self {
        let color = if device.features().contains(Features::RG11B10UFLOAT_RENDERABLE) {
            TextureFormat::Rg11b10Ufloat
        } else {
            TextureFormat::Rgba16Float
        };
        let layouts = Layouts::new(&device);
        let materials = Materials::new(&device, &layouts, sources, color);
        let geometry = Geometry::new(&city);
        let numbers = frame_numbers(&city.header.moods[0].frame);
        let stride = (numbers.len() as u64 * 4).next_multiple_of(device.limits().min_uniform_buffer_offset_alignment.into());
        let buffers = Buffers::new(&device, &geometry, stride, &city.header.moods[0].grade);
        let shadow_maps = std::array::from_fn(|_| {
            let map = textures::target(&device, shadows::MAP_SIZE, shadows::MAP_SIZE, SHADOW_DEPTH);
            map.create_view(&Default::default())
        });
        let views = FrameViews::new(&device, &queue, &city);
        let night = &city.header.night;
        let lamps = Lamps { summer: city.rows(night.summer), winter: city.rows(night.winter), all: city.rows(night.lamps) };
        let light_map = LightMap::new(&device, sources, lamps.summer.len().max(lamps.winter.len()));
        let lit = Lit { clouds: &views.clouds[0], shadows: &shadow_maps, lights: &light_map.view };
        let scene_group = views.bind(&device, &layouts, &buffers.frame, numbers.len(), Some(lit));
        let shadow_group = views.bind(&device, &layouts, &buffers.frame, numbers.len(), None);
        let weather = Weather::new(&device);
        let tile_groups = tile_groups(&device, &queue, &layouts, &city, &geometry);
        let (present, present_layout) = present_pipeline(&device, output);
        let targets = Targets::new(&device, &present_layout, &buffers.grade, color, size);
        let cornices = NearCornices::new(&city);
        let culling = Culling::new(&device, Clusters::new(&city, &geometry), &targets.depth);
        Self {
            device,
            queue,
            city,
            geometry,
            cornices,
            materials,
            buffers,
            numbers,
            mood: 0,
            time: 0.,
            lamps,
            light_map,
            weather,
            layouts,
            views,
            stride,
            scene_group,
            shadow_group,
            tile_groups,
            shadow_maps,
            cascades: [None; 3],
            present,
            present_layout,
            targets,
            color,
            culling,
            is_culling: true,
        }
    }

    fn mood(&self) -> &Mood {
        &self.city.header.moods[self.mood]
    }

    /// Включает погоду по имени. Незнакомое имя ничего не меняет.
    pub fn set_mood(&mut self, name: &str) -> bool {
        let Some(mood) = self.city.header.moods.iter().position(|mood| mood.name == name) else { return false };
        (self.mood, self.time) = (mood, 0.);
        self.numbers = frame_numbers(&self.mood().frame);
        self.queue.write_buffer(&self.buffers.grade, 0, bytemuck::cast_slice(&grade_numbers(&self.mood().grade)));
        self.cascades = [None; 3];
        self.light_map.forget();
        let lit = Lit { clouds: &self.views.clouds[mood], shadows: &self.shadow_maps, lights: &self.light_map.view };
        self.scene_group = self.views.bind(&self.device, &self.layouts, &self.buffers.frame, self.numbers.len(), Some(lit));
        true
    }

    pub fn advance(&mut self, seconds: f32) {
        self.time += seconds;
    }

    pub fn tiles(&self) -> Vec<String> {
        self.city.header.tiles.iter().map(|tile| format!("{}{}", if tile.detail { 'd' } else { 't' }, tile.index)).collect()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if (self.targets.width, self.targets.height) != (width, height) {
            self.targets = Targets::new(&self.device, &self.present_layout, &self.buffers.grade, self.color, (width, height));
            self.culling.resize(&self.device, &self.targets.depth);
        }
    }

    /// `screen` нужен только целому кадру.
    pub fn render(&mut self, shot: &Shot, screen: Option<&TextureView>, work: Work) -> Counts {
        let Targets { width, height, .. } = self.targets;
        let viewer = Viewer { place: DVec2::new(shot.x, shot.y), height: shot.height, screen_height: height as f32 };
        let eye = Vec3::new(shot.x as f32, shot.height, -shot.y as f32);
        let view = View::from_angles(eye, shot.yaw, shot.pitch, width as f32 / height as f32);
        if self.cornices.follow(&self.city, &self.geometry, &viewer) {
            self.queue.write_buffer(&self.buffers.cornices, 0, &self.cornices.rows);
        }
        let wanted = shadows::wanted(eye, shot.height, shot.yaw, self.mood().sun());
        let stale: Vec<usize> =
            (0..3).filter(|&i| work == Work::Shadows || shadows::is_stale(i, self.cascades[i].as_ref(), &wanted[i])).collect();
        for &i in &stale {
            self.cascades[i] = Some(wanted[i]);
        }
        let mut counts = Counts::default();
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.light_up(&mut encoder, &viewer, shot.yaw);
        self.write_frame(&view, width, height);
        let chooser =
            Chooser { city: &self.city, parts: &self.geometry.parts, cornices: &self.cornices.ranges, is_winter: self.mood().is_winter() };
        let shadows: Vec<(usize, Calls)> = stale
            .into_iter()
            .map(|i| {
                let matrix = wanted[i].matrix;
                (i, Calls::new(chooser.choose(&viewer, &Frustum::new(matrix), Pass::Shadow(i)), matrix))
            })
            .collect();
        let scene =
            (work != Work::Shadows).then(|| Calls::new(chooser.choose(&viewer, &Frustum::new(view.matrix), Pass::Main), view.matrix));
        counts.shadow_triangles = shadows.iter().map(|(_, calls)| calls.triangles()).sum();
        counts.triangles = scene.as_ref().map_or(0, Calls::triangles);

        let mut batches = Vec::new();
        if self.is_culling {
            self.culling.begin();
            batches.extend(shadows.iter().map(|(_, calls)| self.culling.add(&calls.packable, calls.matrix, false)));
            batches.extend(scene.iter().map(|calls| self.culling.add(&calls.packable, calls.matrix, true)));
            self.culling.send(&self.queue);
        }
        let (for_shadows, for_scene) = batches.split_at(shadows.len().min(batches.len()));
        if !for_shadows.is_empty() {
            self.culling.run(&mut encoder, for_shadows, false);
        }
        for (place, (i, calls)) in shadows.iter().enumerate() {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(depth_attachment(&self.shadow_maps[*i], LoadOp::Clear(1.), StoreOp::Store)),
                ..Default::default()
            });
            self.begin(&mut pass, &self.shadow_group, *i as u64 + 1);
            counts.draws += self.draw_solid(&mut pass, calls, for_shadows.get(place), Kind::Shadow);
        }
        if let Some(calls) = &scene {
            let mood = self.mood();
            let amounts = Amounts::new(mood.number("uPour"), mood.number("uSnow"), mood.is_winter(), shot.height);
            counts.draws += self.draw_scene(&mut encoder, calls, &chooser.prepass(&calls.packable), for_scene, amounts);
        }
        if let Some(screen) = screen {
            self.show(&mut encoder, screen);
        }
        self.queue.submit([encoder.finish()]);
        counts
    }

    /// Ставит вокруг смотрящего карту пятен и ближние фонари.
    fn light_up(&mut self, encoder: &mut CommandEncoder, viewer: &Viewer, yaw: f32) {
        let (night, wet, is_winter) = (self.mood().number("uNight"), self.mood().number("uWet"), self.mood().is_winter());
        let mut put = |name: &str, values: &[f32]| {
            let at = layout::offset(name).unwrap();
            self.numbers[at..at + values.len()].copy_from_slice(values);
        };
        if night >= 0.02 {
            let spots = if is_winter { &self.lamps.winter } else { &self.lamps.summer };
            let corner = self.light_map.follow(&self.queue, encoder, viewer.place, spots);
            put("uLampO", &[corner.x, corner.y, lights::REACH]);
        }
        if night >= 0.05 && wet >= 0.05 {
            put("uLs", lights::nearest(&self.lamps.all, viewer.place, yaw).as_flattened());
        }
    }

    fn draw_scene(&self, encoder: &mut CommandEncoder, calls: &Calls, prepass: &[Draw], batches: &[Batch], amounts: Amounts) -> u32 {
        // глубина ближних стен нужна отсечению до основного прохода, поэтому с ним она рисуется отдельно
        if !batches.is_empty() {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("walls"),
                color_attachments: &[Some(color_attachment(&self.targets.color, LoadOp::Clear(Color::BLACK), StoreOp::Discard))],
                depth_stencil_attachment: Some(depth_attachment(&self.targets.depth, LoadOp::Clear(1.), StoreOp::Store)),
                ..Default::default()
            });
            self.begin(&mut pass, &self.scene_group, 0);
            self.draw(&mut pass, prepass, |_| Kind::Prepass);
            drop(pass);
            self.culling.run(encoder, batches, true);
        }
        let depth = if batches.is_empty() { LoadOp::Clear(1.) } else { LoadOp::Load };
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(color_attachment(&self.targets.color, LoadOp::Clear(Color::BLACK), StoreOp::Store))],
            depth_stencil_attachment: Some(depth_attachment(&self.targets.depth, depth, StoreOp::Discard)),
            ..Default::default()
        });
        self.begin(&mut pass, &self.scene_group, 0);
        if batches.is_empty() {
            self.draw(&mut pass, prepass, |_| Kind::Prepass);
        }
        let solid = self.draw_solid(&mut pass, calls, batches.first(), Kind::Color);
        pass.set_pipeline(self.materials.get(Kind::Sky));
        pass.set_bind_group(1, &self.tile_groups[0], &[]);
        pass.set_vertex_buffer(0, self.buffers.sky.slice(..));
        pass.draw(0..3, 0..1);
        self.draw(&mut pass, &calls.decals, Kind::Color);
        let falling = self.weather.draw(&mut pass, &self.materials, amounts);
        (prepass.len() + calls.decals.len()) as u32 + solid + falling + 1
    }

    fn show(&self, encoder: &mut CommandEncoder, screen: &TextureView) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("present"),
            color_attachments: &[Some(color_attachment(screen, LoadOp::Clear(Color::BLACK), StoreOp::Store))],
            ..Default::default()
        });
        pass.set_pipeline(&self.present);
        pass.set_bind_group(0, &self.targets.present, &[]);
        pass.draw(0..3, 0..1);
    }

    pub async fn survivors(&self) -> u32 {
        self.culling.survivors(&self.device, &self.queue).await
    }

    fn write_frame(&mut self, view: &View, width: u32, height: u32) {
        let started = self.mood().number("uTime");
        let wind = Vec3::from_slice(&self.mood().frame["uWind"]);
        let mut put = |name: &str, values: &[f32]| {
            let at = layout::offset(name).unwrap();
            self.numbers[at..at + values.len()].copy_from_slice(values);
        };
        put("uTime", &[started + self.time]);
        put("uWsh", &[wind.x * self.time, wind.y * self.time]);
        put("uCam", &view.eye.to_array());
        put("uRes", &[width as f32, height as f32]);
        put("uIVP", &view.matrix.inverse().to_cols_array());
        for (name, cascade) in ["uM0", "uM1", "uM2"].into_iter().zip(&self.cascades) {
            put(name, &cascade.unwrap().lookup().to_cols_array());
        }
        let matrices =
            [Some(view.matrix), self.cascades[0].map(|c| c.matrix), self.cascades[1].map(|c| c.matrix), self.cascades[2].map(|c| c.matrix)];
        let place = layout::offset("uVP").unwrap();
        for (i, matrix) in matrices.into_iter().flatten().enumerate() {
            self.numbers[place..place + 16].copy_from_slice(&matrix.to_cols_array());
            self.queue.write_buffer(&self.buffers.frame, i as u64 * self.stride, bytemuck::cast_slice(&self.numbers));
        }
    }

    fn begin(&self, pass: &mut RenderPass, group: &BindGroup, numbers: u64) {
        pass.set_bind_group(0, group, &[(numbers * self.stride) as u32]);
    }

    /// Всё непрозрачное: что отсекала видеокарта, рисуется по её счётчикам.
    fn draw_solid(&self, pass: &mut RenderPass, calls: &Calls, batch: Option<&Batch>, kind: impl Fn(Material) -> Kind) -> u32 {
        self.draw(pass, &calls.cornices, &kind);
        let packed = match batch {
            Some(batch) => {
                self.draw_packed(pass, batch, &kind);
                batch.calls.len()
            }
            None => {
                self.draw(pass, &calls.packable, &kind);
                calls.packable.len()
            }
        };
        (calls.cornices.len() + packed) as u32
    }

    fn draw(&self, pass: &mut RenderPass, draws: &[Draw], kind: impl Fn(Material) -> Kind) {
        pass.set_index_buffer(self.buffers.indices.slice(..), IndexFormat::Uint32);
        let (mut material, mut tile) = (None, None);
        for draw in draws {
            if material.replace(draw.material) != Some(draw.material) {
                pass.set_pipeline(self.materials.get(kind(draw.material)));
                self.set_vertices(pass, draw.material, None);
            }
            if tile.replace(draw.group) != Some(draw.group) {
                pass.set_bind_group(1, &self.tile_groups[draw.group as usize], &[]);
            }
            pass.draw_indexed(draw.indices.clone(), draw.base_vertex, draw.instances.clone());
        }
    }

    fn draw_packed(&self, pass: &mut RenderPass, batch: &Batch, kind: impl Fn(Material) -> Kind) {
        let (mut material, mut tile, mut is_instanced) = (None, None, None);
        for call in &batch.calls {
            if material.replace(call.material) != Some(call.material) {
                pass.set_pipeline(self.materials.get(kind(call.material)));
                self.set_vertices(pass, call.material, None);
            }
            if tile.replace(call.group) != Some(call.group) {
                pass.set_bind_group(1, &self.tile_groups[call.group as usize], &[]);
            }
            if is_instanced.replace(call.places.is_some()) != Some(call.places.is_some()) {
                let indices = if call.places.is_some() { &self.buffers.indices } else { &self.culling.packed };
                pass.set_index_buffer(indices.slice(..), IndexFormat::Uint32);
            }
            if let Some(places) = call.places {
                self.set_vertices(pass, call.material, Some(places));
            }
            pass.draw_indexed_indirect(&self.culling.arguments, call.arguments);
        }
    }

    /// `packed`: где в общем буфере лежат уцелевшие предметы.
    fn set_vertices(&self, pass: &mut RenderPass, material: Material, packed: Option<u64>) {
        let places = |whole| match packed {
            Some(at) => self.culling.packed.slice(at..),
            None => Buffer::slice(whole, ..),
        };
        match material {
            Material::Wall | Material::WallFar => pass.set_vertex_buffer(0, places(&self.buffers.walls)),
            Material::Cornice => pass.set_vertex_buffer(0, self.buffers.cornices.slice(..)),
            Material::Instanced => {
                pass.set_vertex_buffer(0, self.buffers.props.slice(..));
                pass.set_vertex_buffer(1, places(&self.buffers.places));
            }
            _ => pass.set_vertex_buffer(0, self.buffers.surfaces.slice(..)),
        }
    }
}

/// Вызовы прохода по видам: карнизы отобраны заранее, наклейки идут последними, остальное можно отсекать.
struct Calls {
    matrix: Mat4,
    cornices: Vec<Draw>,
    packable: Vec<Draw>,
    decals: Vec<Draw>,
}

impl Calls {
    fn new(draws: Vec<Draw>, matrix: Mat4) -> Self {
        let (cornices, rest): (Vec<Draw>, Vec<Draw>) = draws.into_iter().partition(|draw| draw.material == Material::Cornice);
        let (decals, packable) = rest.into_iter().partition(|draw| draw.material == Material::Decal);
        Self { matrix, cornices, packable, decals }
    }

    fn triangles(&self) -> u32 {
        [&self.cornices, &self.packable, &self.decals].into_iter().flatten().map(Draw::triangles).sum()
    }
}

impl Buffers {
    fn new(device: &Device, geometry: &Geometry, stride: u64, grade: &Grade) -> Self {
        let filled =
            |label, contents: &[u8], usage| device.create_buffer_init(&BufferInitDescriptor { label: Some(label), contents, usage });
        let empty =
            |label, size, usage| device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        let cornices = geometry.walls.len().max(WALL_STRIDE) as u64;
        Self {
            indices: filled("indices", bytemuck::cast_slice(&geometry.indices), BufferUsages::INDEX),
            walls: filled("walls", &geometry.walls, BufferUsages::VERTEX),
            cornices: empty("cornices", cornices, BufferUsages::VERTEX | BufferUsages::COPY_DST),
            surfaces: filled("surfaces", &geometry.surfaces, BufferUsages::VERTEX),
            props: filled("props", &geometry.props, BufferUsages::VERTEX),
            places: filled("places", &geometry.places, BufferUsages::VERTEX),
            sky: filled("sky", bytemuck::cast_slice(&[-1f32, -1., 0., 3., -1., 0., -1., 3., 0.]), BufferUsages::VERTEX),
            frame: empty("frame", stride * PASSES, BufferUsages::UNIFORM | BufferUsages::COPY_DST),
            grade: filled("grade", bytemuck::cast_slice(&grade_numbers(grade)), BufferUsages::UNIFORM | BufferUsages::COPY_DST),
        }
    }
}

fn grade_numbers(grade: &Grade) -> [f32; 8] {
    let ([a, b, c], [d, e, f]) = (grade.highlights, grade.shadows);
    [a, b, c, grade.exposure, d, e, f, grade.saturation]
}

impl Targets {
    fn new(device: &Device, layout: &BindGroupLayout, grade: &Buffer, format: TextureFormat, (width, height): (u32, u32)) -> Self {
        let view = |format| textures::target(device, width, height, format).create_view(&Default::default());
        let color = view(format);
        let present = device.create_bind_group(&BindGroupDescriptor {
            label: Some("present"),
            layout,
            entries: &[bound(0, BindingResource::TextureView(&color)), bound(1, grade.as_entire_binding())],
        });
        Self { width, height, depth: view(DEPTH), color, present }
    }
}

/// Что меняется вместе со светом: облака погоды, карты теней, пятна фонарей.
struct Lit<'a> {
    clouds: &'a HashMap<String, TextureView>,
    shadows: &'a [TextureView; 3],
    lights: &'a TextureView,
}

/// Текстуры, общие для всего города.
struct FrameViews {
    views: Vec<Option<TextureView>>,
    /// облака каждой погоды
    clouds: Vec<HashMap<String, TextureView>>,
    empty: TextureView,
    empty_shadow: TextureView,
    repeat: Sampler,
    clamp: Sampler,
    shadow: Sampler,
}

impl FrameViews {
    fn new(device: &Device, queue: &Queue, city: &City) -> Self {
        let maps = &city.header.maps;
        let upload = |name: &str, picture: &Picture| textures::upload(device, queue, city, picture, name == "uFa");
        let linear = |address: AddressMode, anisotropy_clamp| {
            device.create_sampler(&SamplerDescriptor {
                address_mode_u: address,
                address_mode_v: address,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                anisotropy_clamp,
                ..Default::default()
            })
        };
        let clouds = |mood: &Mood| mood.maps.iter().map(|(name, picture)| (name.clone(), upload(name, picture))).collect();
        Self {
            clouds: city.header.moods.iter().map(clouds).collect(),
            views: TEXTURES.iter().map(|(name, _)| maps.get(*name).map(|picture| upload(name, picture))).collect(),
            empty: textures::target(device, 1, 1, TextureFormat::Rgba8Unorm).create_view(&Default::default()),
            empty_shadow: textures::target(device, 1, 1, SHADOW_DEPTH).create_view(&Default::default()),
            repeat: linear(AddressMode::Repeat, 4),
            clamp: linear(AddressMode::ClampToEdge, 1),
            shadow: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                compare: Some(CompareFunction::LessEqual),
                ..Default::default()
            }),
        }
    }

    fn bind(&self, device: &Device, layouts: &Layouts, frame: &Buffer, length: usize, lit: Option<Lit>) -> BindGroup {
        let numbers = BufferBinding { buffer: frame, offset: 0, size: BufferSize::new(length as u64 * 4) };
        let mut entries = vec![bound(0, BindingResource::Buffer(numbers))];
        for (i, ((name, kind), view)) in TEXTURES.iter().zip(&self.views).enumerate() {
            let changing = lit.as_ref().and_then(|lit| match *name {
                "uLamp" => Some(lit.lights),
                _ if kind.ends_with("Shadow") => Some(&lit.shadows[i]),
                _ => lit.clouds.get(*name),
            });
            let empty = if kind.ends_with("Shadow") { &self.empty_shadow } else { &self.empty };
            let view = changing.or(view.as_ref()).unwrap_or(empty);
            entries.push(bound(i as u32 + 1, BindingResource::TextureView(view)));
        }
        entries.push(bound(SAMPLER_REPEAT, BindingResource::Sampler(&self.repeat)));
        entries.push(bound(SAMPLER_CLAMP, BindingResource::Sampler(&self.clamp)));
        entries.push(bound(SAMPLER_SHADOW, BindingResource::Sampler(&self.shadow)));
        device.create_bind_group(&BindGroupDescriptor { label: Some("frame"), layout: &layouts.frame, entries: &entries })
    }
}

fn tile_groups(device: &Device, queue: &Queue, layouts: &Layouts, city: &City, geometry: &Geometry) -> Vec<BindGroup> {
    let views: Vec<_> = city.header.textures.iter().map(|picture| textures::upload(device, queue, city, picture, true)).collect();
    let group = |group: &crate::geometry::Group| {
        let [x, y, z, scale] = group.origin;
        let numbers = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("tile"),
            contents: bytemuck::cast_slice(&[x, y, z, scale, group.atlas[0], group.atlas[1], 0., 0.]),
            usage: BufferUsages::UNIFORM,
        });
        device.create_bind_group(&BindGroupDescriptor {
            label: Some("tile"),
            layout: &layouts.tile,
            entries: &[bound(0, numbers.as_entire_binding()), bound(1, BindingResource::TextureView(&views[group.texture]))],
        })
    };
    geometry.groups.iter().map(group).collect()
}

fn bound(binding: u32, resource: BindingResource) -> BindGroupEntry {
    BindGroupEntry { binding, resource }
}

fn color_attachment(view: &TextureView, load: LoadOp<Color>, store: StoreOp) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load, store } }
}

fn depth_attachment(view: &TextureView, load: LoadOp<f32>, store: StoreOp) -> RenderPassDepthStencilAttachment<'_> {
    RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load, store }), stencil_ops: None }
}

fn present_pipeline(device: &Device, format: TextureFormat) -> (RenderPipeline, BindGroupLayout) {
    let module = device.create_shader_module(include_wgsl!("../shaders/present.wgsl"));
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("present"),
        layout: None,
        vertex: VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
        primitive: PrimitiveState::default(),
        depth_stencil: None,
        multisample: MultisampleState::default(),
        fragment: Some(FragmentState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let layout = pipeline.get_bind_group_layout(0);
    (pipeline, layout)
}
