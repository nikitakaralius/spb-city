//! Переводит пару шейдеров игры (GLSL ES 3.00) в WGSL и рассказывает, какие данные им нужны.

pub mod block;
mod conditions;
mod text;

use block::{Field, declare, place};
use naga::ShaderStage;
use naga::back::wgsl;
use naga::front::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use text::{mentions, rename, replace};

/// Общие значения игры, затем значения прохода. Раскладка одна на все шейдеры.
pub struct Shared {
    fields: Vec<Field>,
}

/// Это рендер узнаёт сам в начале каждого прохода.
const PASS: [(&str, &str, usize); 4] =
    [("projectionMatrix", "mat4", 0), ("viewMatrix", "mat4", 0), ("cameraPosition", "vec3", 0), ("viewportSize", "vec2", 0)];

impl Shared {
    /// Имя, вид и длина массива каждого общего значения.
    pub fn new<'a>(values: impl IntoIterator<Item = (&'a str, &'a str, usize)>) -> Self {
        Self { fields: place(values.into_iter().chain(PASS)) }
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Vertex,
    Fragment,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Texture {
    pub name: String,
    /// вид, как в GLSL: sampler2D, sampler2DShadow, sampler2DArray, sampler3D
    pub kind: String,
    /// привязка текстуры; привязка её сэмплера на единицу больше
    pub binding: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Attribute {
    pub name: String,
    pub kind: String,
    pub location: usize,
}

#[derive(Serialize)]
pub struct Program {
    #[serde(skip)]
    pub vertex: String,
    #[serde(skip)]
    pub fragment: String,
    /// свои числа материала и сетки
    pub own: Vec<Field>,
    /// размер своего буфера в числах
    pub own_size: usize,
    pub textures: Vec<Texture>,
    pub attributes: Vec<Attribute>,
    /// рисует точки: каждая точка это квадрат из четырёх вершин
    pub is_points: bool,
    pub uses_shared: bool,
}

/// Целые в памяти вершины: имя и `i` или `u`. Шейдер ждёт дробные.
pub type Integers = BTreeMap<String, char>;

fn clean(source: &str) -> String {
    let text = replace(source, r"(?s)/\*.*?\*/|//[^\n]*", "");
    let text = conditions::resolve(&text);
    let text = replace(&text, r"#version[^\n]*|precision \w+ \w+;|invariant \w+;", "");
    replace(&text, r"\b(highp|mediump|lowp)\s+", "")
}

struct Uniform {
    name: String,
    kind: String,
    count: usize,
}

/// Забирает объявления uniform из текста.
fn take_uniforms(text: &str) -> (String, Vec<Uniform>) {
    let declaration = Regex::new(r"uniform\s+(\w+)\s+([^;{]+);").unwrap();
    let item = Regex::new(r"^(\w+)\s*(?:\[\s*(\d+)\s*\])?$").unwrap();
    let found = declaration.captures_iter(text).flat_map(|c| {
        let kind = c[1].to_owned();
        let names: Vec<Uniform> = c[2]
            .split(',')
            .filter_map(|name| item.captures(name.trim()))
            .map(|name| Uniform {
                name: name[1].to_owned(),
                kind: kind.clone(),
                count: name.get(2).map_or(0, |count| count.as_str().parse().unwrap()),
            })
            .collect();
        names
    });
    let uniforms = found.collect();
    (declaration.replace_all(text, "").into_owned(), uniforms)
}

/// Целые атрибуты объявляем целыми, а в тексте шейдера превращаем в дробные.
fn with_integers(source: &str, integers: &Integers) -> String {
    let mut text = source.to_owned();
    // игра сама делает это для Direct3D: #define aP vec4(aP)
    let itself = Regex::new(r"#define (\w+) vec\d\((\w+)\)\n").unwrap();
    let done: Vec<String> = itself.captures_iter(&text).filter(|c| c[1] == c[2]).map(|c| c[0].to_owned()).collect();
    for define in done {
        text = text.replace(&define, "");
        let name = define.split_whitespace().nth(1).unwrap();
        text = replace(&text, &format!(r"\bin [iu](vec\d) {name}\b"), &format!("in $1 {name}"));
    }
    let declaration = Regex::new(r"\bin (float|vec\d) ([\w, ]+);").unwrap();
    let declared: Vec<(String, String)> = declaration
        .captures_iter(&text)
        .flat_map(|c| c[2].split(',').map(|name| (name.trim().to_owned(), c[1].to_owned())).collect::<Vec<_>>())
        .collect();
    text = declaration
        .replace_all(&text, |c: &regex::Captures| {
            c[2].split(',').map(|name| format!("in {} {};", &c[1], name.trim())).collect::<Vec<_>>().join("\n")
        })
        .into_owned();
    for (name, kind) in declared {
        let Some(sign) = integers.get(&name) else { continue };
        let whole = match (kind.as_str(), sign) {
            ("float", 'u') => "uint".to_owned(),
            ("float", _) => "int".to_owned(),
            (kind, sign) => format!("{sign}{kind}"),
        };
        let line = format!("in {kind} {name};");
        text = text.replacen(&line, "\u{1}", 1);
        text = rename(&text, &name, &format!("{kind}({name}_i)"));
        text = text.replacen('\u{1}', &format!("in {whole} {name}_i;"), 1);
    }
    text
}

/// Точек с размером в WebGPU нет: вместо точки рисуем квадрат.
fn with_squares(source: &str, stage: Stage) -> String {
    if stage == Stage::Fragment {
        return format!("in vec2 pointCoord;\n{}", source.replace("gl_PointCoord", "pointCoord"));
    }
    format!("out vec2 pointCoord;\nfloat pointSize=1.;\n{}", source.replace("gl_PointSize", "pointSize"))
}

const SQUARE: &str = "vec2 corner=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.;\
    pointCoord=vec2(corner.x,-corner.y)*.5+.5;gl_Position.xy+=corner*pointSize/viewportSize*gl_Position.w;";

/// Строки картинки в памяти идут снизу вверх, как в WebGL, а глубина от нуля до единицы.
fn with_our_clip_space(source: &str, is_points: bool) -> String {
    let square = if is_points { SQUARE } else { "" };
    let text = Regex::new(r"\bvoid main\(\s*(void)?\s*\)").unwrap().replace(source, "void place_()").into_owned();
    format!("{text}\nvoid main(){{place_();{square}gl_Position.y=-gl_Position.y;gl_Position.z=(gl_Position.z+gl_Position.w)*.5;}}\n")
}

fn with_textures(source: &str, textures: &[Texture]) -> String {
    let mut text = source.to_owned();
    let mut head = String::new();
    for Texture { name, kind, binding } in textures {
        let sampler = if kind.ends_with("Shadow") { "samplerShadow" } else { "sampler" };
        let image = kind.replacen("sampler", "texture", 1).replace("Shadow", "");
        text = rename(&text, name, &format!("{kind}({name}_t,{name}_s)"));
        head += &format!(
            "layout(set=2,binding={binding}) uniform {image} {name}_t;layout(set=2,binding={}) uniform {sampler} {name}_s;\n",
            binding + 1
        );
    }
    head + &text
}

fn to_wgsl(text: &str, stage: Stage) -> Result<String, String> {
    let stage = if stage == Stage::Vertex { ShaderStage::Vertex } else { ShaderStage::Fragment };
    let mut module = glsl::Frontend::default().parse(&glsl::Options::from(stage), text).map_err(|errors| errors.emit_to_string(text))?;
    naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
    let info = Validator::new(ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY, Capabilities::all())
        .validate(&module)
        .map_err(|error| error.emit_to_string(text))?;
    let wgsl = wgsl::write_string(&module, &info, wgsl::WriterFlags::empty()).map_err(|error| error.to_string())?;
    Ok(format!("diagnostic(off, derivative_uniformity);\n{wgsl}"))
}

pub fn translate(vertex: &str, fragment: &str, shared: &Shared, integers: &Integers) -> Result<Program, String> {
    let (vertex, mut uniforms) = take_uniforms(&with_integers(&clean(vertex), integers));
    let (fragment, more) = take_uniforms(&clean(fragment));
    for uniform in more {
        if !uniforms.iter().any(|known| known.name == uniform.name) {
            uniforms.push(uniform);
        }
    }
    uniforms.retain(|uniform| mentions(&vertex, &uniform.name) || mentions(&fragment, &uniform.name));
    let is_points = mentions(&vertex, "gl_PointSize");
    let is_shared = |name: &str| shared.fields.iter().any(|field| field.name == name);
    let uses_shared = is_points || uniforms.iter().any(|uniform| is_shared(&uniform.name));
    let own = uniforms.iter().filter(|uniform| !uniform.kind.starts_with("sampler") && !is_shared(&uniform.name));
    let own = place(own.map(|uniform| (uniform.name.as_str(), uniform.kind.as_str(), uniform.count)));
    let samplers = uniforms.iter().filter(|uniform| uniform.kind.starts_with("sampler"));
    let textures: Vec<Texture> = samplers
        .enumerate()
        .map(|(i, uniform)| Texture { name: uniform.name.clone(), kind: uniform.kind.clone(), binding: i as u32 * 2 })
        .collect();
    let head = format!(
        "#version 450\n{}{}",
        if uses_shared { declare("Shared", 0, &shared.fields) } else { String::new() },
        declare("Own", 1, &own)
    );

    let prepare = |source: &str, stage| {
        let text = if is_points { with_squares(source, stage) } else { source.to_owned() };
        let (vertex_index, instance) =
            if is_points { ("int(gl_InstanceIndex)", "0") } else { ("int(gl_VertexIndex)", "int(gl_InstanceIndex)") };
        let text = text::tidy(&text.replace("gl_VertexID", vertex_index).replace("gl_InstanceID", instance));
        text::one_function_per_texture(&text)
    };
    let vertex = with_textures(&text::at_top_level(&prepare(&vertex, Stage::Vertex)), &textures);
    let fragment = with_textures(&prepare(&fragment, Stage::Fragment), &textures);

    let mut attributes: Vec<Attribute> = Vec::new();
    let vertex = text::number_places(&vertex, "in", |name, kind| {
        let location = attributes.len();
        let name = integers.contains_key(name.trim_end_matches("_i")).then(|| name.trim_end_matches("_i")).unwrap_or(name);
        attributes.push(Attribute { name: name.into(), kind: kind.into(), location });
        location
    });
    let mut passed: Vec<String> = Vec::new();
    let vertex = text::number_places(&vertex, "out", |name, _| {
        passed.push(name.into());
        passed.len() - 1
    });
    let mut missing = None;
    let fragment = text::number_places(&fragment, "in", |name, _| {
        passed.iter().position(|known| known == name).unwrap_or_else(|| {
            missing = Some(name.to_owned());
            0
        })
    });
    if let Some(name) = missing.filter(|name| fragment.matches(name.as_str()).count() > 1) {
        return Err(format!("вершинный шейдер не передаёт {name}"));
    }
    let mut targets = 0;
    let fragment = text::number_places(&fragment, "out", |_, _| {
        targets += 1;
        targets - 1
    });
    let vertex = with_our_clip_space(&vertex, is_points);
    Ok(Program {
        vertex: to_wgsl(&(head.clone() + &vertex), Stage::Vertex).map_err(|error| format!("вершинный: {error}"))?,
        fragment: to_wgsl(&(head + &fragment), Stage::Fragment).map_err(|error| format!("фрагментный: {error}"))?,
        own_size: block::size(&own),
        own,
        textures,
        attributes,
        is_points,
        uses_shared,
    })
}
