//! Запись кадров без видеокарты, вторая половина `game/tools/lib/frames.ts`.
#![allow(dead_code)]

use gpu::scene::*;
use render::Workshop;
use render::materials::ShaderText;
use serde_json::Value;
use shared::digest::Digest;
use shared::math::{Mat4, Vec2, Vec3, Vec4};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Общие значения шейдеров с начальными числами.
pub fn shared_uniforms() -> Uniforms {
    let none = None::<TextureKey>;
    let mut uniforms = Uniforms::new()
        .with("uCtO", Vec4::new(0.0, 0.0, 1.0, 0.0))
        .with("uGi", 1)
        .with("uShm", 1)
        .with("uPud", 0.1)
        .with("uCar", Vec4::ZERO)
        .with("uSir", Vec4::new(0.0, 1000000.0, 0.0, 1000000.0))
        .with("uWl", -2.2)
        .with("uCab", Vec4::ZERO)
        .with("uLampO", Vec3::new(0.0, 0.0, 1024.0))
        .with("uFwP", Vec3::new(-330.0, 130.0, -600.0))
        .with("uLampG", Vec3::new(0.0, 0.0, 12288.0))
        .with("uCloud", 0.5)
        .with("uRes", Vec2::ZERO)
        .with("uRon", 1)
        .with("uLs", vec![Vec4::new(100000.0, 100000.0, 5.0, 0.0); 10])
        .with("uRasS", Vec2::new(1.0, 1.0))
        .with("uHole", Vec2::new(3000.0, 0.0))
        .with("uPx", 0.001)
        .with("uSt", Vec4::new(1.0, 0.0, 0.0, 0.0))
        .with("uCx", Vec2::ZERO)
        .with("uWx", Vec4::new(0.0, 0.0, 0.0, 1.0))
        .with("uWsh", Vec2::ZERO)
        .with("uBolt", Vec4::new(0.0, 0.0, 1.0, 0.0))
        .with("uClP", Vec4::new(0.0, 0.0, 1.0, 0.0));
    for name in ["uSun", "uSunC", "uAmbT", "uAmbB", "uZen", "uHor", "uGlow", "uHr2", "uCam", "uTx", "uFwC", "uCa", "uCb", "uWind"] {
        uniforms = uniforms.with(name, Vec3::ZERO);
    }
    for name in
        ["uNight", "uWinter", "uAut", "uWet", "uTime", "uClip", "uLit", "uMq", "uFast", "uFr", "uSsr", "uPour", "uSnow", "uGy", "uDrop"]
    {
        uniforms = uniforms.with(name, 0);
    }
    for name in
        ["uFa", "uCt", "uS0", "uS1", "uS2", "uLamp", "uLampF", "uMt", "uRefl", "uRas", "uSea", "uRip", "uClA", "uClB", "uClS", "tDrop"]
    {
        uniforms = uniforms.with(name, none);
    }
    for name in ["uM0", "uM1", "uM2", "uVP", "uIVP"] {
        uniforms = uniforms.with(name, Mat4::IDENTITY);
    }
    uniforms
}

/// Эталонный отпечаток из файла.
pub fn print_of(reference: &str, name: &str) -> String {
    serde_json::from_str::<Value>(reference).unwrap()["prints"][name].as_str().unwrap().to_owned()
}

/// Печатает числа, если задан DUMP: так ищут, где разошлись. Запускать с `--nocapture`.
pub fn dump(label: &str, values: &[f64]) {
    static IS_ON: OnceLock<bool> = OnceLock::new();
    if *IS_ON.get_or_init(|| std::env::var_os("DUMP").is_some()) {
        let row: Vec<String> = values.iter().map(|value| shared::js::to_text(*value)).collect();
        println!("{label} {}", row.join(" "));
    }
}

type ReadyRule = Box<dyn Fn(u32) -> bool>;

/// Мастерская без видеокарты: материалы есть, проходы записываются.
pub struct Recorder {
    images: HashMap<TextureKey, f64>,
    pub materials: Vec<MaterialKey>,
    passes: Vec<f64>,
    draws: Vec<f64>,
    is_ready: ReadyRule,
}

impl Recorder {
    /// `is_ready`: собран ли материал с таким номером, считая с единицы.
    pub fn new(is_ready: impl Fn(u32) -> bool + 'static) -> Self {
        Self { images: HashMap::new(), materials: Vec::new(), passes: Vec::new(), draws: Vec::new(), is_ready: Box::new(is_ready) }
    }

    fn number_of(&mut self, key: Option<TextureKey>) -> f64 {
        let next = self.images.len() as f64 + 1.0;
        key.map_or(0.0, |key| *self.images.entry(key).or_insert(next))
    }

    fn flatten(&mut self, value: &UniformValue) -> Vec<f64> {
        match value {
            UniformValue::Number(value) => vec![*value],
            UniformValue::Vec2(value) => value.to_array().to_vec(),
            UniformValue::Vec3(value) => value.to_array().to_vec(),
            UniformValue::Vec4(value) => value.to_array().to_vec(),
            UniformValue::Mat4(value) => value.elements.to_vec(),
            UniformValue::Vecs4(values) => values.iter().flat_map(|value| value.to_array()).collect(),
            UniformValue::Texture(key) => vec![self.number_of(*key)],
            other => panic!("такого в погоде и воде нет: {other:?}"),
        }
    }

    fn read_values(&mut self, uniforms: &Uniforms) -> Vec<(String, Vec<f64>)> {
        let mut names: Vec<&str> = uniforms.iter().map(|(name, _)| name).collect();
        names.sort_unstable();
        names.into_iter().map(|name| (name.to_owned(), self.flatten(&uniforms.get(name).unwrap().get()))).collect()
    }

    /// Всё, что кадр отдал шейдерам.
    pub fn note_frame(&mut self, digest: &mut Digest, label: &str, store: &Store, shared: &Uniforms) {
        dump(&format!("frame {label}"), &[]);
        digest.numbers(&std::mem::take(&mut self.passes));
        for (name, numbers) in self.read_values(shared) {
            dump(&name, &numbers);
            digest.numbers(&numbers);
        }
        for (at, key) in self.materials.clone().into_iter().enumerate() {
            for (name, numbers) in self.read_values(&store[key].uniforms) {
                dump(&format!("{}.{name}", at + 1), &numbers);
                digest.numbers(&numbers);
            }
        }
    }
}

/// Только то, что дойдёт до видеокарты: нарисованные углы и их вершины.
fn used_part(geometry: &Geometry) -> Vec<f64> {
    let index = geometry.index().unwrap().numbers();
    let corners: Vec<f64> = (0..index.len().min(geometry.draw_range.count)).map(|at| index.get(at)).collect();
    let last = corners.iter().fold(0.0, |most: f64, corner| most.max(corner + 1.0)) as usize;
    let mut numbers = Vec::new();
    for (_, attribute) in geometry.attributes() {
        let (list, stride) = (attribute.buffer.numbers(), attribute.buffer.stride());
        numbers.extend((0..last * stride).map(|at| list.get(at)));
    }
    numbers.extend(corners);
    numbers
}

impl Recorder {
    pub fn note_draw(&mut self, row: &[f64]) {
        self.draws.push(row.len() as f64);
        self.draws.extend(row);
    }

    /// Картинку стёрли.
    pub fn note_clear(&mut self, target: &RenderTarget) {
        let mut row = vec![self.number_of(Some(target.color)), target.width().into(), target.height().into()];
        if target.is_scissored {
            row.extend(target.scissor.to_array());
        }
        self.note_draw(&row);
    }

    pub fn take_draws(&mut self) -> Vec<f64> {
        std::mem::take(&mut self.draws)
    }
}

impl Workshop for Recorder {
    fn create_material(
        &mut self,
        store: &mut Store,
        vertex: ShaderText,
        fragment: ShaderText,
        uniforms: Uniforms,
        adjust: &dyn Fn(&mut Material),
    ) -> MaterialKey {
        let mut material = Material::new(vertex, fragment).with_uniforms(uniforms);
        adjust(&mut material);
        let key = store.add_material(material);
        self.materials.push(key);
        key
    }

    fn is_ready(&mut self, _store: &mut Store, material: MaterialKey) -> bool {
        let at = self.materials.iter().position(|key| *key == material);
        (self.is_ready)(at.map_or(0, |at| at as u32 + 1))
    }

    fn paint(&mut self, store: &mut Store, material: Option<MaterialKey>, target: TargetKey, layer: u32) {
        // материалы, созданные в обход мастерской, получают номер при первом рисовании
        if let Some(new) = material.filter(|material| !self.materials.contains(material)) {
            self.materials.push(new);
        }
        let number = material.map_or(0, |material| self.materials.iter().position(|key| *key == material).unwrap() + 1);
        let target = &store[target];
        let mut row = vec![number as f64, self.number_of(Some(target.color)), target.width().into(), target.height().into(), layer.into()];
        if target.is_scissored {
            row.extend(target.scissor.to_array());
        }
        dump("pass", &row);
        self.passes.extend(row);
        if let Some(material) = material {
            for (name, numbers) in self.read_values(&store[material].uniforms.clone()) {
                dump(&format!("  {name}"), &numbers);
                self.passes.extend(numbers);
            }
        }
    }

    fn draw(&mut self, store: &mut Store, scene: Option<NodeKey>, target: TargetKey) {
        self.note_clear(&store[target]);
        if let Some(scene) = scene {
            let mesh = store[scene].children()[0];
            self.note_draw(&used_part(&store[store[mesh].geometry().unwrap()]));
        }
    }
}

/// Число для отпечатка: граница рисования без конца это бесконечность.
pub fn note_node(digest: &mut Digest, store: &Store, node: NodeKey) {
    let node = &store[node];
    let range = store[node.geometry().unwrap()].draw_range;
    let count = if range.count == WHOLE { f64::INFINITY } else { range.count as f64 };
    let row = [f64::from(u8::from(node.is_visible)), node.render_order, range.start as f64, count];
    dump("child", &row);
    digest.numbers(&row);
}

pub fn note_buffer(digest: &mut Digest, buffer: &Buffer) {
    let numbers = buffer.numbers();
    let row: Vec<f64> = (0..numbers.len()).map(|at| numbers.get(at)).collect();
    digest.numbers(&row);
}
