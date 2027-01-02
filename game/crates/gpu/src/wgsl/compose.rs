use super::numbers::{declare_fields, read_type};
use super::source::{Declaration, Declarations, reachable, read_declarations, rename};
use super::{Field, Kind, Value, place_fields, size_of};
use indexmap::IndexMap;
use std::collections::HashMap;
use std::rc::Rc;

/// Это рендер узнаёт сам в начале каждого прохода.
const PASS: [(&str, Kind); 6] = [
    ("projectionMatrix", Kind::Mat4),
    ("viewMatrix", Kind::Mat4),
    ("cameraPosition", Kind::Vec3),
    ("viewportSize", Kind::Vec2),
    ("eyeClip", Kind::Vec4),
    ("depthTurn", Kind::Vec2),
];

/// Общие значения игры, затем значения прохода. Раскладка одна на все шейдеры.
pub fn place_shared(values: impl IntoIterator<Item = Value>) -> Vec<Field> {
    let pass = PASS.map(|(name, kind)| Value { name: name.to_owned(), kind, count: 0 });
    place_fields(values.into_iter().chain(pass))
}

/// Вид картинки, которую читает шейдер.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageKind {
    Flat,
    Layers,
    Volume,
    /// глубина, с которой сравнивают
    Shadow,
}

impl ImageKind {
    fn of_type(name: &str) -> Option<ImageKind> {
        Some(match name {
            "texture_2d<f32>" => ImageKind::Flat,
            "texture_2d_array<f32>" => ImageKind::Layers,
            "texture_3d<f32>" => ImageKind::Volume,
            "texture_depth_2d" => ImageKind::Shadow,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub name: String,
    pub kind: ImageKind,
    /// привязка картинки; привязка её сэмплера на единицу больше
    pub binding: u32,
    pub in_vertex: bool,
    pub in_fragment: bool,
}

/// Столбец вершин, который читает шейдер.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub name: String,
    pub kind: Option<Kind>,
    pub location: u32,
}

/// В памяти целое, а шейдер ждёт дробное.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Integer {
    Signed,
    Unsigned,
}

/// Собранная пара шейдеров на WGSL и данные, которые им нужны.
#[derive(Debug)]
pub struct Shaders {
    pub vertex: String,
    pub fragment: String,
    /// свои числа материала и сетки
    pub own: Vec<Field>,
    pub own_size: usize,
    pub textures: Vec<Picture>,
    pub attributes: Vec<Input>,
    pub is_points: bool,
}

/// Что видеокарта сообщает шейдеру сама.
struct Given {
    name: &'static str,
    ty: &'static str,
    source: &'static str,
    source_ty: &'static str,
    value: &'static str,
}

const FROM_GPU: [Given; 2] = [
    Given { name: "vertexIndex", ty: "i32", source: "vertex_index", source_ty: "u32", value: "i32(given_vertexIndex)" },
    Given { name: "instanceIndex", ty: "i32", source: "instance_index", source_ty: "u32", value: "i32(given_instanceIndex)" },
];

const TO_FRAGMENT: [Given; 2] = [
    Given { name: "fragCoord", ty: "vec4f", source: "position", source_ty: "vec4f", value: "given_fragCoord" },
    Given { name: "isFront", ty: "bool", source: "front_facing", source_ty: "bool", value: "given_isFront" },
];

const HEADER: &str = "diagnostic(off, derivative_uniformity);\n";
const UNIFORM: &str = "@group(0) @binding(0) var<uniform> game: Game;\n";
const OWN: &str = "@group(1) @binding(0) var<uniform> own: Own;\n";

/// Точек с размером в WebGPU нет: вместо точки рисуем квадрат.
const SQUARE: &str = "  let corner = vec2f(vec2u(given_corner & 1u, given_corner >> 1u)) * 2.0 - 1.0;
  pointCoord = vec2f(corner.x, -corner.y) * 0.5 + 0.5;
  clipPosition = vec4f(clipPosition.xy + corner * pointSize / game.viewportSize * clipPosition.w, clipPosition.zw);
";

/// Строки картинки в памяти идут снизу вверх, а z шейдеры считают от дальней границы: там он ноль, ближе меньше нуля.
const PLACE: &str = "vec4f(clipPosition.x, -clipPosition.y, dot(clipPosition.zw, game.depthTurn), clipPosition.w)";

/// Разбирает один шейдер вместе с общим началом.
pub fn read_shader(source: &str) -> Result<Declarations, String> {
    let mut declarations = read_declarations(crate::shaders::engine::page::gpu::wgsl::PRELUDE)?;
    declarations.extend(read_declarations(source)?);
    Ok(declarations)
}

/// Помнит разобранные тексты: каждый разбирается один раз.
#[derive(Default)]
pub struct ShaderTexts(HashMap<Rc<str>, Rc<Declarations>>);

impl ShaderTexts {
    pub fn read(&mut self, source: &Rc<str>) -> Result<Rc<Declarations>, String> {
        if let Some(known) = self.0.get(source) {
            return Ok(Rc::clone(known));
        }
        let read = Rc::new(read_shader(source)?);
        self.0.insert(Rc::clone(source), Rc::clone(&read));
        Ok(read)
    }
}

type Parts = [Rc<Declaration>];

fn has(parts: &Parts, name: &str) -> bool {
    parts.iter().any(|part| part.words.contains(name))
}

fn is_made(part: &Declaration) -> bool {
    matches!(part.role.as_str(), "fn" | "const" | "var")
}

fn is_integer(ty: &str) -> bool {
    Kind::of_type(ty).is_some_and(Kind::is_whole)
}

/// В вершинном шейдере уровень картинки сам не выбирается: берём верхний.
fn at_top_level(text: &str) -> String {
    const CALL: &str = "textureSample(";
    let mut result = text.replace("textureSampleCompare(", "textureSampleCompareLevel(");
    let mut from = 0;
    while let Some(at) = result[from..].find(CALL).map(|at| at + from) {
        let inside = at + CALL.len();
        let mut depth = 1;
        let mut end = inside;
        for letter in result[inside..].bytes() {
            end += 1;
            depth += i32::from(letter == b'(') - i32::from(letter == b')');
            if depth == 0 {
                break;
            }
        }
        result = format!("{}textureSampleLevel({}, 0.0){}", &result[..at], &result[inside..end - 1], &result[end..]);
        from = at + 1;
    }
    result
}

fn body(parts: &Parts, places: &HashMap<&str, String>) -> String {
    let made: Vec<&str> = parts.iter().filter(|part| is_made(part)).map(|part| part.text.as_str()).collect();
    rename(&made.join("\n"), |word| places.get(word).map(String::as_str))
}

fn privates(parts: &Parts, roles: &[&str]) -> String {
    let chosen = parts.iter().filter(|part| roles.contains(&part.role.as_str()));
    chosen.map(|part| format!("var<private> {}: {};\n", part.name, part.ty)).collect()
}

/// Объявления, входы и первые строки для того, что сообщает видеокарта.
fn given(parts: &Parts, list: &[Given]) -> (String, Vec<String>, String) {
    let used = || list.iter().filter(|given| has(parts, given.name));
    (
        used().map(|given| format!("var<private> {}: {};\n", given.name, given.ty)).collect(),
        used().map(|given| format!("@builtin({}) given_{}: {}", given.source, given.name, given.source_ty)).collect(),
        used().map(|given| format!("  {} = {};\n", given.name, given.value)).collect(),
    )
}

/// Какого типа столбец в памяти сетки.
fn whole_type(ty: &str, integer: Integer) -> String {
    let (single, letter) = match integer {
        Integer::Signed => ("i32", "i"),
        Integer::Unsigned => ("u32", "u"),
    };
    if ty == "f32" {
        return single.to_owned();
    }
    ty.strip_suffix('f').map_or_else(|| ty.to_owned(), |vector| format!("{vector}{letter}"))
}

struct Passed {
    name: String,
    ty: String,
    place: String,
}

struct Painted {
    place: String,
    name: String,
    ty: String,
    value: String,
}

/// Значения игры, разложенные по буферам.
struct Inputs<'a> {
    shared_fields: &'a [Field],
    shared: Vec<String>,
    own: Vec<Field>,
    images: Vec<(String, String, ImageKind)>,
}

impl<'a> Inputs<'a> {
    fn read(parts: impl Iterator<Item = &'a Rc<Declaration>>, shared_fields: &'a [Field]) -> Result<Self, String> {
        let mut uniforms: IndexMap<&str, &Declaration> = IndexMap::new();
        for part in parts.filter(|part| part.role == "uniform") {
            uniforms.entry(&part.name).or_insert(part);
        }
        let (mut shared, mut own, mut images) = (Vec::new(), Vec::new(), Vec::new());
        for (&name, part) in &uniforms {
            if let Some(kind) = ImageKind::of_type(&part.ty) {
                images.push((name.to_owned(), part.ty.clone(), kind));
                continue;
            }
            let (kind, count) = read_type(&part.ty).ok_or_else(|| format!("Непонятный вид значения {name}: {}", part.ty))?;
            // под именем общего значения шейдер может держать своё, другого вида
            if shared_fields.iter().any(|field| field.name == name && field.kind == kind) {
                shared.push(name.to_owned());
            } else {
                own.push(Value { name: name.to_owned(), kind, count });
            }
        }
        Ok(Self { shared_fields, shared, own: place_fields(own), images })
    }

    fn head(&self, parts: &Parts, is_vertex: bool) -> String {
        let mut text = HEADER.to_owned();
        if is_vertex || self.shared.iter().any(|name| has(parts, name)) {
            text += &declare_fields("Game", self.shared_fields);
            text += UNIFORM;
        }
        if self.own.iter().any(|field| has(parts, &field.name)) {
            text += &declare_fields("Own", &self.own);
            text += OWN;
        }
        for (i, (name, ty, kind)) in self.images.iter().enumerate().filter(|(_, (name, ..))| has(parts, name)) {
            let comparison = if *kind == ImageKind::Shadow { "_comparison" } else { "" };
            text += &format!("@group(2) @binding({}) var {name}: {ty};\n", i * 2);
            text += &format!("@group(2) @binding({}) var {name}Sampler: sampler{comparison};\n", i * 2 + 1);
        }
        text
    }

    /// Под каким именем шейдер найдёт значение.
    fn places(&self) -> HashMap<&str, String> {
        let shared = self.shared.iter().map(|name| (name.as_str(), format!("game.{name}")));
        shared.chain(self.own.iter().map(|field| (field.name.as_str(), format!("own.{}", field.name)))).collect()
    }
}

/// Собирает из пары разобранных шейдеров игры готовые модули и описывает, какие данные им нужны.
/// integers: столбцы сетки, которые в памяти целые. is_soft: края сглаживаются по прозрачности.
pub fn compose_shaders(
    vertex: &Declarations,
    fragment: &Declarations,
    shared_fields: &[Field],
    integers: &HashMap<String, Integer>,
    is_soft: bool,
) -> Result<Shaders, String> {
    let roots: &[&str] = if is_soft { &["main", "coverageOf"] } else { &["main"] };
    let mut vertex_parts = reachable(vertex, roots);
    vertex_parts.retain(|part| part.name != "coverageOf");
    let fragment_parts = reachable(fragment, roots);
    let inputs = Inputs::read(vertex_parts.iter().chain(&fragment_parts), shared_fields)?;
    let places = inputs.places();
    let is_points = has(&vertex_parts, "pointSize");

    let attributes: Vec<&Declaration> = vertex_parts.iter().filter(|part| part.role == "in").map(|part| &**part).collect();
    let taken: Vec<&Declaration> = fragment_parts.iter().filter(|part| part.role.ends_with("in")).map(|part| &**part).collect();
    for part in &taken {
        if !vertex_parts.iter().any(|from| from.name == part.name && from.role.ends_with("out")) {
            return Err(format!("вершинный шейдер не передаёт {}", part.name));
        }
    }
    let mut passed: Vec<Passed> = taken
        .iter()
        .enumerate()
        .map(|(location, part)| {
            let flat = if part.role.starts_with("flat") || is_integer(&part.ty) { " @interpolate(flat)" } else { "" };
            Passed { name: part.name.clone(), ty: part.ty.clone(), place: format!("@location({location}){flat}") }
        })
        .collect();
    if is_points && has(&fragment_parts, "pointCoord") {
        passed.push(Passed { name: "pointCoord".to_owned(), ty: "vec2f".to_owned(), place: format!("@location({})", passed.len()) });
    }

    let vertex = write_vertex(&vertex_parts, &inputs, &places, &attributes, &passed, integers, is_points);
    let fragment = write_fragment(&fragment_parts, &inputs, &places, &passed, is_soft);
    let textures = inputs.images.iter().enumerate().map(|(i, (name, _, kind))| Picture {
        name: name.clone(),
        kind: *kind,
        binding: i as u32 * 2,
        in_vertex: has(&vertex_parts, name),
        in_fragment: has(&fragment_parts, name),
    });
    let attributes = attributes.iter().enumerate().map(|(location, part)| Input {
        name: part.name.clone(),
        kind: Kind::of_type(&part.ty),
        location: location as u32,
    });
    Ok(Shaders {
        vertex,
        fragment,
        own_size: size_of(&inputs.own),
        textures: textures.collect(),
        attributes: attributes.collect(),
        is_points,
        own: inputs.own.clone(),
    })
}

fn write_vertex(
    parts: &Parts,
    inputs: &Inputs,
    places: &HashMap<&str, String>,
    attributes: &[&Declaration],
    passed: &[Passed],
    integers: &HashMap<String, Integer>,
    is_points: bool,
) -> String {
    let (given_globals, given_inputs, starts) = given(parts, if is_points { &[] } else { &FROM_GPU });
    let mut entries: Vec<String> = Vec::new();
    if is_points {
        entries.extend(["@builtin(vertex_index) given_corner: u32", "@builtin(instance_index) given_point: u32"].map(str::to_owned));
    }
    entries.extend(given_inputs);
    entries.extend(attributes.iter().enumerate().map(|(location, Declaration { name, ty, .. })| {
        let ty = integers.get(name).map_or_else(|| ty.clone(), |&integer| whole_type(ty, integer));
        format!("@location({location}) given_{name}: {ty}")
    }));

    let mut text = inputs.head(parts, true);
    text += "var<private> clipPosition: vec4f;\n";
    if is_points {
        text += "var<private> pointSize: f32 = 1.0;\nvar<private> pointCoord: vec2f;\nvar<private> vertexIndex: i32;\nvar<private> instanceIndex: i32;\n";
    }
    text += &given_globals;
    text += &privates(parts, &["in", "out", "flat out"]);
    text += "\n";
    text += &at_top_level(&body(parts, places));
    text += "\nstruct Passed {\n  @builtin(position) place: vec4f,\n";
    for Passed { name, ty, place } in passed {
        text += &format!("  {place} {name}: {ty},\n");
    }
    text += &format!("}}\n\n@vertex\nfn vertexMain({}) -> Passed {{\n", entries.join(", "));
    if is_points {
        text += "  vertexIndex = i32(given_point);\n";
    }
    text += &starts;
    for Declaration { name, ty, .. } in attributes {
        text +=
            &if integers.contains_key(name) { format!("  {name} = {ty}(given_{name});\n") } else { format!("  {name} = given_{name};\n") };
    }
    text += "  main();\n";
    if is_points {
        text += SQUARE;
    }
    let results: Vec<&str> = [PLACE].into_iter().chain(passed.iter().map(|part| part.name.as_str())).collect();
    text += &format!("  return Passed({});\n}}\n", results.join(", "));
    text
}

fn write_fragment(parts: &Parts, inputs: &Inputs, places: &HashMap<&str, String>, passed: &[Passed], is_soft: bool) -> String {
    let (given_globals, mut entries, starts) = given(parts, &TO_FRAGMENT);
    entries.extend(passed.iter().map(|Passed { name, ty, place }| format!("{place} given_{name}: {ty}")));
    let writes_depth = has(parts, "fragDepth");
    let outs = || parts.iter().filter(|part| part.role == "out");
    let mut results: Vec<Painted> = outs()
        .enumerate()
        .map(|(location, part)| Painted {
            place: format!("@location({location})"),
            name: part.name.clone(),
            ty: part.ty.clone(),
            value: part.name.clone(),
        })
        .collect();
    let mut add = |place: &str, name: &str, ty: &str, value: String| {
        results.push(Painted { place: place.to_owned(), name: name.to_owned(), ty: ty.to_owned(), value });
    };
    if writes_depth {
        add("@builtin(frag_depth)", "fragDepth", "f32", "fragDepth".to_owned());
    }
    if let Some(first) = outs().next().filter(|_| is_soft) {
        add("@builtin(sample_mask)", "mask", "u32", format!("coverageOf({}.w)", first.name));
    }

    let mut text = inputs.head(parts, false);
    text += &given_globals;
    if writes_depth {
        text += "var<private> fragDepth: f32;\n";
    }
    for Passed { name, ty, .. } in passed {
        text += &format!("var<private> {name}: {ty};\n");
    }
    text += &privates(parts, &["out"]);
    text += "\n";
    text += &body(parts, places);
    text += "\n";
    if !results.is_empty() {
        text += "struct Painted {\n";
        for Painted { place, name, ty, .. } in &results {
            text += &format!("  {place} {name}: {ty},\n");
        }
        text += "}\n";
    }
    let output = if results.is_empty() { "" } else { " -> Painted" };
    text += &format!("\n@fragment\nfn fragmentMain({}){output} {{\n{starts}", entries.join(", "));
    for Passed { name, .. } in passed {
        text += &format!("  {name} = given_{name};\n");
    }
    text += "  main();\n";
    if !results.is_empty() {
        let values: Vec<&str> = results.iter().map(|result| result.value.as_str()).collect();
        text += &format!("  return Painted({});\n", values.join(", "));
    }
    text += "}\n";
    text
}
