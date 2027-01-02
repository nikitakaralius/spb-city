//! Повторяет перебор из `game/tools/wgsl-pairs.ts`: те же пары, те же `#define`, тот же отпечаток.

use gpu::wgsl::{Field, Integer, compose_shaders, read_shader};
use sha1::{Digest, Sha1};
use std::collections::{BTreeSet, HashMap};

const INTEGERS: [(&str, Integer); 5] =
    [("aP", Integer::Signed), ("aE", Integer::Signed), ("aN", Integer::Signed), ("iA", Integer::Unsigned), ("position", Integer::Unsigned)];

fn macros_of(text: &str) -> BTreeSet<&str> {
    let directives = ["#ifdef", "#ifndef", "#if", "#elif"];
    text.lines()
        .filter_map(|line| line.trim_start().split_once(char::is_whitespace))
        .filter(|(name, _)| directives.contains(name))
        .flat_map(|(_, condition)| condition.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '_'))
        .filter(|word| !word.is_empty() && *word != "defined")
        .collect()
}

fn defines_for(vertex: &str, fragment: &str) -> Vec<String> {
    let macros: Vec<&str> = macros_of(vertex).union(&macros_of(fragment)).copied().collect();
    let mut sets = vec![String::new()];
    sets.extend(macros.iter().map(|one| format!("#define {one}\n")));
    for (i, one) in macros.iter().enumerate() {
        sets.extend(macros[i + 1..].iter().map(|two| format!("#define {one}\n#define {two}\n")));
    }
    sets
}

fn compose_one(vertex: &str, fragment: &str, fields: &[Field], integers: &HashMap<String, Integer>, is_soft: bool) -> String {
    let made = read_shader(vertex).and_then(|vertex| compose_shaders(&vertex, &read_shader(fragment)?, fields, integers, is_soft));
    let Ok(made) = made else { return "не собирается".to_owned() };
    let mut parts = vec![made.vertex, made.fragment, made.own_size.to_string(), made.is_points.to_string()];
    parts.extend(made.own.iter().map(|Field { name, kind, count, offset }| format!("{name} {} {count} {offset}", kind.type_name())));
    parts.extend(made.textures.iter().map(|one| {
        let kind = match one.kind {
            gpu::wgsl::ImageKind::Flat => "sampler2D",
            gpu::wgsl::ImageKind::Layers => "sampler2DArray",
            gpu::wgsl::ImageKind::Volume => "sampler3D",
            gpu::wgsl::ImageKind::Shadow => "sampler2DShadow",
        };
        format!("{} {kind} {} {} {}", one.name, one.binding, one.in_vertex, one.in_fragment)
    }));
    parts.extend(
        made.attributes
            .iter()
            .map(|one| format!("{} {} {}", one.name, one.kind.map_or("undefined", |kind| kind.type_name()), one.location)),
    );
    parts.join("\0")
}

/// Отпечаток всех сборок вершинного шейдера с этими фрагментными.
pub fn hash_pairs(vertex: &str, fragments: &[String], common: [&str; 2], fields: &[Field]) -> String {
    let [uniforms, lib] = common;
    let whole: HashMap<String, Integer> = INTEGERS.iter().map(|(name, integer)| ((*name).to_owned(), *integer)).collect();
    let mut hash = Sha1::new();
    for fragment in fragments {
        for defines in defines_for(vertex, fragment) {
            for (uniforms, lib) in [("", ""), (uniforms, lib)] {
                for (integers, is_soft) in [(&HashMap::new(), false), (&whole, true)] {
                    let vertex = format!("{defines}{uniforms}{vertex}");
                    let fragment = format!("{defines}{uniforms}{lib}{fragment}");
                    hash.update(compose_one(&vertex, &fragment, fields, integers, is_soft));
                    hash.update("\0");
                }
            }
        }
    }
    hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}
