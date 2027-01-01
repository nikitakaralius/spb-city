//! Переводит пару шейдеров игры (GLSL ES 3.00) в WGSL и рассказывает, какие данные им нужны.

pub mod block;
mod conditions;
mod text;

use block::{Field, declare, place};
use naga::ShaderStage;
use naga::back::wgsl;
use naga::front::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use regex::Captures;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use text::{mentions, regex, rename, replace};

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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Texture {
    pub name: String,
    /// вид, как в GLSL: sampler2D, sampler2DShadow, sampler2DArray, sampler3D
    pub kind: String,
    /// привязка текстуры; привязка её сэмплера на единицу больше
    pub binding: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attribute {
    pub name: String,
    pub kind: String,
    pub location: usize,
}

#[derive(Serialize, Deserialize)]
pub struct Program {
    pub vertex: String,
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

/// Сколько из четырёх точек сглаживания закрыть при такой прозрачности.
const COVERAGE: &str = "
fn coverage_(alpha: f32) -> u32 {
    let masks = array<u32, 5>(0u, 1u, 9u, 7u, 15u);
    return masks[u32(clamp(alpha, 0f, 1f) * 4f + 0.5f)];
}
";

impl Program {
    /// Листва сглаживается по прозрачности. Видеокарта умеет это сама, но только с картинкой, где прозрачность хранится.
    pub fn soften(&mut self) {
        let result = regex(r"(struct FragmentOutput \{\s*@location\(0\) \w+: vec4<f32>,)");
        let end = regex(r"return FragmentOutput\((\w+)\);");
        let text = result.replace(&self.fragment, "$1\n    @builtin(sample_mask) mask: u32,").into_owned();
        self.fragment = end.replace_all(&text, "return FragmentOutput($1, coverage_($1.w));").into_owned() + COVERAGE;
    }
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
    let declaration = regex(r"uniform\s+(\w+)\s+([^;{]+);");
    let item = regex(r"^(\w+)\s*(?:\[\s*(\d+)\s*\])?$");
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
    let itself = regex(r"#define (\w+) vec\d\((\w+)\)\n");
    let done: Vec<String> = itself.captures_iter(&text).filter(|c| c[1] == c[2]).map(|c| c[0].to_owned()).collect();
    for define in done {
        text = text.replace(&define, "");
        let name = define.split_whitespace().nth(1).unwrap();
        text = replace(&text, &format!(r"\bin [iu](vec\d) {name}\b"), &format!("in $1 {name}"));
    }
    let declaration = regex(r"\bin (float|vec\d) ([\w, ]+);");
    let declared: Vec<(String, String)> = declaration
        .captures_iter(&text)
        .flat_map(|c| c[2].split(',').map(|name| (name.trim().to_owned(), c[1].to_owned())).collect::<Vec<_>>())
        .collect();
    text = declaration
        .replace_all(&text, |c: &Captures| {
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
    let text = regex(r"\bvoid main\(\s*(void)?\s*\)").replace(source, "void place_()").into_owned();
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

/// Сборщик шейдеров для Metal порой теряет отбрасывание, после которого ещё много кода: точка рисуется, как целая.
/// Выходим сразу. Из функций со значением так не выйти, их не трогаем.
fn leave_after_discard(wgsl: &str) -> String {
    let mut has_value = false;
    let lines = wgsl.lines().map(|line| {
        if line.starts_with("fn ") {
            has_value = line.contains("->");
        }
        if has_value { line.to_owned() } else { line.replace("discard;", "discard; return;") }
    });
    lines.collect::<Vec<_>>().join("\n") + "\n"
}

fn to_wgsl(text: &str, stage: Stage) -> Result<String, String> {
    let stage = if stage == Stage::Vertex { ShaderStage::Vertex } else { ShaderStage::Fragment };
    let mut module = glsl::Frontend::default().parse(&glsl::Options::from(stage), text).map_err(|errors| errors.emit_to_string(text))?;
    naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
    let info = Validator::new(ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY, Capabilities::all())
        .validate(&module)
        .map_err(|error| error.emit_to_string(text))?;
    let wgsl = wgsl::write_string(&module, &info, wgsl::WriterFlags::empty()).map_err(|error| error.to_string())?;
    Ok(format!("diagnostic(off, derivative_uniformity);\n{}", leave_after_discard(&wgsl)))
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
    // под именем общего значения шейдер может держать своё, другого вида
    let is_shared = |uniform: &Uniform| shared.fields.iter().any(|field| field.name == uniform.name && field.kind == uniform.kind);
    let uses_shared = is_points || uniforms.iter().any(is_shared);
    let own = uniforms.iter().filter(|uniform| !uniform.kind.starts_with("sampler") && !is_shared(uniform));
    let own = place(own.map(|uniform| (uniform.name.as_str(), uniform.kind.as_str(), uniform.count)));
    let samplers = uniforms.iter().filter(|uniform| uniform.kind.starts_with("sampler"));
    let textures: Vec<Texture> = samplers
        .enumerate()
        .map(|(i, uniform)| Texture { name: uniform.name.clone(), kind: uniform.kind.clone(), binding: i as u32 * 2 })
        .collect();
    let shared_fields: Vec<Field> = shared
        .fields
        .iter()
        .map(|field| {
            let is_taken = own.iter().any(|known| known.name == field.name);
            Field { name: if is_taken { format!("{}_shared", field.name) } else { field.name.clone() }, ..field.clone() }
        })
        .collect();
    let head = format!(
        "#version 450\n{}{}",
        if uses_shared { declare("Shared", 0, &shared_fields) } else { String::new() },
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
        let name = name.strip_suffix("_i").filter(|name| integers.contains_key(*name)).unwrap_or(name);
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

#[cfg(test)]
mod tests {
    use super::*;

    const VERTEX: &str = "#version 300 es\nin vec3 position;out vec2 vU;void main(){vU=position.xy;gl_Position=vec4(position,1);}";

    #[test]
    fn soften_color_output_writes_coverage() {
        let fragment = "#version 300 es\nprecision highp float;in vec2 vU;out vec4 O;void main(){O=vec4(vU,0,vU.x);}";
        let mut program = translate(VERTEX, fragment, &Shared::new([]), &Integers::new()).unwrap();

        program.soften();

        assert_eq!(program.fragment.matches("sample_mask").count(), 1);
        assert_eq!(program.fragment.matches("coverage_(").count(), 2);
        naga::front::wgsl::parse_str(&program.fragment).unwrap();
    }

    #[test]
    fn translate_discard_leaves_only_plain_functions() {
        let fragment = "#version 300 es\nprecision highp float;in vec2 vU;out vec4 O;\
            float f(float x){if(x<.5)discard;return x;}void main(){if(vU.x<.1)discard;O=vec4(f(vU.y));}";

        let program = translate(VERTEX, fragment, &Shared::new([]), &Integers::new()).unwrap();

        assert_eq!(program.fragment.matches("discard;").count(), 2);
        assert_eq!(program.fragment.matches("discard; return;").count(), 1);
        naga::front::wgsl::parse_str(&program.fragment).unwrap();
    }

    #[test]
    fn translate_own_value_under_shared_name_keeps_both() {
        let fragment = "#version 300 es\nprecision highp float;in vec2 vU;out vec4 O;uniform vec2 uPx;uniform float uTime;void main(){O=vec4(uPx+vU,uTime,1);}";
        let shared = Shared::new([("uPx", "float", 0), ("uTime", "float", 0)]);

        let program = translate(VERTEX, fragment, &shared, &Integers::new()).unwrap();

        assert_eq!(program.own.iter().map(|field| field.kind.as_str()).collect::<Vec<_>>(), ["vec2"]);
        assert!(program.uses_shared);
    }
}
