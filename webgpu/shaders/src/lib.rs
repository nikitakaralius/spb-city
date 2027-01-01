//! Переводит готовые шейдеры игры (GLSL ES 3.00) в WGSL.

mod conditions;

use naga::ShaderStage;
use naga::back::wgsl;
use naga::front::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use regex::{Captures, Regex};

pub use layout::{FRAME, LIGHT_MAP, SAMPLER_CLAMP, SAMPLER_REPEAT, SAMPLER_SHADOW, TEXTURES};

#[derive(Clone, Copy, PartialEq)]
pub enum Stage {
    Vertex,
    Fragment,
}

fn prelude() -> String {
    let mut text = String::from("#version 450\nlayout(std140,set=0,binding=0) uniform Frame{\n");
    for (name, kind) in FRAME {
        text += &format!("{kind} {name};\n");
    }
    text += "};\nlayout(std140,set=1,binding=0) uniform Tile{vec4 tileOrigin;vec4 tileAtlas;};\n";
    for (i, (name, kind)) in TEXTURES.iter().enumerate() {
        let kind = kind.replace("sampler", "texture").replace("Shadow", "");
        text += &format!("layout(set=0,binding={}) uniform {kind} {name}_t;\n", i + 1);
    }
    text += &format!(
        "layout(set=0,binding={SAMPLER_REPEAT}) uniform sampler repeat_s;\n\
         layout(set=0,binding={SAMPLER_CLAMP}) uniform sampler clamp_s;\n\
         layout(set=0,binding={SAMPLER_SHADOW}) uniform samplerShadow shadow_s;\n\
         layout(set=1,binding=1) uniform texture2D uRas_t;\n"
    );
    text
}

/// Кадр WebGPU растёт вниз, кадр WebGL вверх.
const FLIPPED_DERIVATIVE: &str = "float flipY(float v){return -dFdy(v);}\n\
    vec2 flipY(vec2 v){return -dFdy(v);}\nvec3 flipY(vec3 v){return -dFdy(v);}\n";

/// В вершинном шейдере уровень текстуры сам не выбирается: берём верхний.
fn at_top_level(source: &str) -> String {
    let call = Regex::new(r"\btexture\(").unwrap();
    let mut text = source.to_owned();
    while let Some(found) = call.find(&text).map(|found| found.range()) {
        let (start, mut depth) = (found.start, 0);
        let end = text[start..]
            .char_indices()
            .find(|(_, c)| {
                depth += i32::from(*c == '(') - i32::from(*c == ')');
                *c == ')' && depth == 0
            })
            .map(|(i, _)| start + i)
            .expect("скобка не закрыта");
        text.insert_str(end, ",0.");
        text.replace_range(found, "textureLod(");
    }
    text
}

/// Вырезает функцию с такой подписью: возвращает её место и текст.
fn function(source: &str, signature: &str) -> Option<(std::ops::Range<usize>, String)> {
    let start = source.find(signature)?;
    let mut depth = 0;
    for (i, c) in source[start..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let end = start + i + 1;
                    return Some((start..end, source[start..end].to_owned()));
                }
            }
            _ => {}
        }
    }
    None
}

/// GLSL не передаёт сэмплер в функцию так, как нужно WGSL: заводим копию на каждую карту теней.
fn split_by_shadow_map(mut source: String, signature: &str, argument: &str) -> String {
    let Some((range, body)) = function(&source, signature) else { return source };
    let name = &signature[signature.find(' ').unwrap() + 1..signature.find('(').unwrap()];
    let uses = Regex::new(&format!(r"\b{argument}\b")).unwrap();
    let copies: String = ["uS0", "uS1", "uS2"]
        .iter()
        .map(|map| {
            let body = body.replacen(&format!("sampler2DShadow {argument}"), "", 1);
            let body = body.replacen(&format!("{name}(,"), &format!("{name}{map}("), 1);
            let body = body.replacen(&format!("{name}("), &format!("{name}{map}("), 1);
            let body = body.replace(",)", ")");
            uses.replace_all(&body, *map).into_owned() + "\n"
        })
        .collect();
    source.replace_range(range, &copies);
    source
}

fn with_samplers(source: &str) -> String {
    let mut text = source.to_owned();
    for (name, kind) in TEXTURES.iter().chain(&[("uRas", "sampler2D")]) {
        let sampler = match (*name, *kind) {
            (_, "sampler2DShadow") => "shadow_s",
            ("uMt" | "uClS" | "uClA" | "uClB" | "uFa", _) => "repeat_s",
            _ => "clamp_s",
        };
        let uses = Regex::new(&format!(r"\b{name}\b")).unwrap();
        text = uses.replace_all(&text, format!("{kind}({name}_t,{sampler})")).into_owned();
    }
    text
}

/// Нумерует входы и выходы: вершинные выходы и фрагментные входы объявлены в одном порядке.
fn with_locations(source: &str) -> String {
    let declaration = Regex::new(r"(?m)(^|;)[ \t]*((?:flat )?)(in|out) (\w+) ([\w, ]+);").unwrap();
    let (mut inputs, mut outputs) = (0, 0);
    let mut text = source.to_owned();
    loop {
        let next = declaration.replace(&text, |c: &Captures| {
            let counter = if &c[3] == "in" { &mut inputs } else { &mut outputs };
            let lines: String = c[5]
                .split(',')
                .map(|name| {
                    *counter += 1;
                    format!("layout(location={}) {}{} {} {};", *counter - 1, &c[2], &c[3], &c[4], name.trim())
                })
                .collect();
            format!("{}{lines}", &c[1])
        });
        if next == text {
            return text;
        }
        text = next.into_owned();
    }
}

/// Точек с размером в WebGPU нет: вместо точки рисуем квадрат из четырёх вершин.
/// Без размера кадра точка летит в карту света: у неё своя сторона, и строки в ней идут снизу вверх.
fn with_squares(source: &str, stage: Stage) -> String {
    let direction = if stage == Stage::Vertex { "out" } else { "in" };
    let text = source.replacen("void main()", &format!("\n{direction} vec2 pointCoord;\nvoid main()"), 1);
    if stage == Stage::Fragment {
        return text.replace("gl_PointCoord", "pointCoord");
    }
    let (side, flip) = if Regex::new(r"\buRes\b").unwrap().is_match(source) {
        ("uRes".to_owned(), "")
    } else {
        (format!("vec2({LIGHT_MAP}.)"), "gl_Position.y=-gl_Position.y;")
    };
    let text = text.replace("gl_PointSize", "pointSize").replacen("void main()", "float pointSize;\nvoid main()", 1);
    let end = text.rfind('}').expect("у шейдера нет конца");
    format!(
        "{}vec2 corner=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.;pointCoord=vec2(corner.x,-corner.y)*.5+.5;\
         gl_Position.xy+=corner*pointSize/{side}*gl_Position.w;{flip}}}",
        &text[..end]
    )
}

/// Убирает то, чего нет в новой записи, и подставляет свои объявления.
pub fn modernize(source: &str, stage: Stage) -> String {
    let drop = |text: &str, pattern: &str| Regex::new(pattern).unwrap().replace_all(text, "").into_owned();
    let mut text = drop(source, r"(?s)/\*.*?\*/|//[^\n]*");
    text = conditions::resolve(&text);
    text = drop(&text, r"precision \w+ \w+;|invariant gl_Position;");
    text = drop(&text, r"uniform [^;{]+;");
    if text.contains("gl_Point") {
        text = with_squares(&text, stage);
    }
    let to_float = Regex::new(r"#define (\w+) vec\d\((\w+)\)\n").unwrap();
    let integers: Vec<String> = to_float.captures_iter(&text).filter(|c| c[1] == c[2]).map(|c| c[1].into()).collect();
    for name in integers {
        let define = Regex::new(&format!(r"#define {name} (vec\d)\({name}\)\n")).unwrap();
        let float = define.captures(&text).unwrap()[1].to_owned();
        text = define.replace(&text, "").into_owned();
        let uses = Regex::new(&format!(r"(in [iu]vec\d )?\b{name}\b")).unwrap();
        text = uses
            .replace_all(&text, |c: &Captures| match c.get(1) {
                Some(declaration) => format!("{}{name}_i", declaration.as_str()),
                None => format!("{float}({name}_i)"),
            })
            .into_owned();
    }
    text = text.replace("modelMatrix[3]", "tileOrigin");
    for (name, place) in [("uS", "tileOrigin.w"), ("uRasS", "tileAtlas.xy")] {
        text = Regex::new(&format!(r"\b{name}\b")).unwrap().replace_all(&text, place).into_owned();
    }
    text = text.replace("dFdy(", "flipY(").replace("gl_VertexID", "int(gl_VertexIndex)");
    let next_array = Regex::new(r"\),(\w+\[\d+\]=float)").unwrap();
    text = next_array.replace_all(&text, ");float $1").into_owned();
    // код после безусловного возврата naga не принимает
    text = text.replace("return;", "if(true)return;");
    text = split_by_shadow_map(text, "float sm(sampler2DShadow s", "s");
    text = split_by_shadow_map(text, "float tx_(float k,sampler2DShadow s", "s");
    for map in ["uS0", "uS1", "uS2"] {
        text = text.replace(&format!("sm({map},"), &format!("sm{map}("));
        text = Regex::new(&format!(r"tx_\((\w+),{map}\)")).unwrap().replace_all(&text, format!("tx_{map}($1)")).into_owned();
    }
    text = with_samplers(&text);
    text = with_locations(&text);
    if stage == Stage::Fragment {
        text = FLIPPED_DERIVATIVE.to_owned() + &text;
    } else {
        text = at_top_level(&text);
        text = text.replace("void main()", "void place()");
        text += "\nvoid main(){place();gl_Position.z=(gl_Position.z+gl_Position.w)*.5;}\n";
    }
    prelude() + &text
}

pub fn to_wgsl(source: &str, stage: Stage) -> Result<String, String> {
    let text = modernize(source, stage);
    let stage = if stage == Stage::Vertex { ShaderStage::Vertex } else { ShaderStage::Fragment };
    let mut module = glsl::Frontend::default().parse(&glsl::Options::from(stage), &text).map_err(|errors| errors.emit_to_string(&text))?;
    naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
    let info = Validator::new(ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY, Capabilities::all())
        .validate(&module)
        .map_err(|error| format!("{error:?}"))?;
    let wgsl = wgsl::write_string(&module, &info, wgsl::WriterFlags::empty()).map_err(|error| error.to_string())?;
    Ok(format!("diagnostic(off, derivative_uniformity);\n{wgsl}"))
}
