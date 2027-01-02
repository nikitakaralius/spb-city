use super::uniforms::{NOWHERE, PostUniforms};
use crate::screen_pass::ScreenPass;
use gpu::draw::Renderer;
use gpu::scene::{Blend, Blending, Material, MaterialKey, Store, UniformValue, Uniforms};
use gpu::shaders::engine::page::shaders::post_effects as effects;
use gpu::shaders::engine::page::shaders::postprocess::{AMBIENT_OCCLUSION_FRAG, OCCLUSION_BLUR_FRAG, SCREEN_VERT};
use gpu::{BlendFactor, BlendOperation};
use shared::math::{Vec2, Vec3};
use shared::shader_text::fill_slots;
use std::collections::HashMap;

/// Затенение углов, с которым собирается кадр.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Occlusion {
    /// одним проходом, сглаживает сама сборка
    Cheap,
    Blurred,
}

/// Какой свет ложится поверх сцены при сборке кадра.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LightParts {
    pub occlusion: Option<Occlusion>,
    pub has_shafts: bool,
    pub has_indirect: bool,
    pub has_reflections: bool,
}

impl LightParts {
    fn defines(self) -> String {
        let occlusion = match self.occlusion {
            None => "",
            Some(Occlusion::Cheap) => "#define AO\n#define AO4\nuniform uAoP: vec2f;\n",
            Some(Occlusion::Blurred) => "#define AO\n",
        };
        occlusion.to_owned() + &flags(&[(self.has_shafts, "SHF"), (self.has_indirect, "GIC"), (self.has_reflections, "RF")])
    }
}

/// Что делает последний проход.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FinalParts {
    /// свет ложится здесь же: отдельной сборки кадра не было
    pub light: Option<LightParts>,
    pub has_simple_bloom: bool,
    pub has_stars: bool,
    pub has_sun: bool,
    pub has_film: bool,
    pub has_drops: bool,
    pub has_chroma: bool,
    pub is_sharp: bool,
}

impl FinalParts {
    fn defines(self) -> String {
        let light = self.light.map(LightParts::defines).filter(|light| !light.is_empty());
        let light = light.map_or(String::new(), |light| light + "#define COMPO\n");
        let rest = [
            (self.has_stars, "STARS"),
            (self.has_sun, "SUNF"),
            (self.has_film, "FILM"),
            (self.has_drops, "DROP"),
            (self.has_chroma, "CHR"),
            (self.is_sharp, "SHP"),
        ];
        flags(&[(self.has_simple_bloom, "BL2")]) + &light + &flags(&rest)
    }
}

fn flags(list: &[(bool, &str)]) -> String {
    list.iter().filter(|(is_on, _)| *is_on).map(|(_, name)| format!("#define {name}\n")).collect()
}

/// Проход обработки вместе с тем, что меняет его шейдер.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pass {
    Occlusion { is_precise: bool },
    CheapOcclusion { is_precise: bool },
    OcclusionBlur,
    Shafts { is_dense: bool },
    ShaftsBlur,
    IndirectDownsample,
    IndirectLight,
    IndirectBlur,
    Reflections { is_full: bool },
    Temporal,
    MotionBlur,
    BloomDownsample { is_first: bool, is_cheap: bool },
    BloomUpsample,
    BloomAverage,
    WideBloom,
    Starburst,
    Mix(LightParts),
    Final(FinalParts),
}

fn with_effects(source: &str, defines: &str) -> String {
    fill_slots(source, &[("effects", defines)]).expect("в шейдере сборки есть место для эффектов")
}

impl Pass {
    /// Вершинный и фрагментный шейдеры прохода.
    pub fn shaders(self) -> [String; 2] {
        let occlusion = |is_precise| if is_precise { effects::HALF_RES_OCCLUSION_FRAG } else { AMBIENT_OCCLUSION_FRAG };
        let fragment = match self {
            Pass::Occlusion { is_precise } => occlusion(is_precise).to_owned(),
            Pass::CheapOcclusion { is_precise } => "#define G4\n".to_owned() + occlusion(is_precise),
            Pass::OcclusionBlur => OCCLUSION_BLUR_FRAG.to_owned(),
            Pass::Shafts { is_dense } => {
                let (steps, reach) = if is_dense { (36, "700.") } else { (20, "420.") };
                format!("#define NLM 32\n#define STN {steps}\n#define STL {reach}\n{}", effects::LIGHT_SHAFTS_FRAG)
            }
            Pass::ShaftsBlur => effects::SHAFTS_BLUR_FRAG.to_owned(),
            Pass::IndirectDownsample => "#define GMX 6.\n".to_owned() + effects::DOWNSAMPLE_COLOR_DEPTH_FRAG,
            Pass::IndirectLight => effects::INDIRECT_LIGHT_FRAG.to_owned(),
            Pass::IndirectBlur => effects::INDIRECT_BLUR_FRAG.to_owned(),
            Pass::Reflections { is_full } => {
                format!("#define SSN {}\n{}", if is_full { 26 } else { 18 }, effects::SCREEN_REFLECTION_FRAG)
            }
            Pass::Temporal => effects::TEMPORAL_ANTIALIAS_FRAG.to_owned(),
            Pass::MotionBlur => effects::MOTION_BLUR_FRAG.to_owned(),
            Pass::BloomDownsample { is_first, is_cheap } => {
                flags(&[(is_first, "FIRST"), (is_cheap, "CHEAP")]) + effects::BLOOM_DOWNSAMPLE_FRAG
            }
            Pass::BloomUpsample => effects::BLOOM_UPSAMPLE_FRAG.to_owned(),
            Pass::BloomAverage => effects::AVERAGE16_FRAG.to_owned(),
            Pass::WideBloom => effects::WIDE_BLOOM_FRAG.to_owned(),
            Pass::Starburst => effects::STARBURST_FRAG.to_owned(),
            Pass::Mix(light) => with_effects(effects::ATMOSPHERE_COMPOSITE_FRAG, &light.defines()),
            Pass::Final(parts) => with_effects(effects::COMPOSITE_FRAG, &parts.defines()),
        };
        let vertex = match self {
            Pass::Final(parts) => flags(&[(parts.has_sun, "SUNF")]) + effects::COMPOSITE_VERT,
            _ => SCREEN_VERT.to_owned(),
        };
        [vertex, fragment]
    }

    /// Значения, которые есть только у этого прохода.
    fn own_uniforms(self, shared: &Uniforms) -> Uniforms {
        let empty = || UniformValue::Texture(None);
        let blur = || Uniforms::new().with("tA", empty()).with("uD", Vec2::ZERO).with("uT", 1);
        match self {
            Pass::Occlusion { .. } | Pass::CheapOcclusion { .. } => Uniforms::new().with("uPx", Vec2::ZERO),
            Pass::Shafts { .. } => shared.clone(),
            Pass::IndirectDownsample => Uniforms::new().with("tC", empty()).with("uPx", Vec2::ZERO),
            Pass::IndirectLight => Uniforms::new().with("tA", empty()).with("uPx", Vec2::ZERO),
            Pass::Reflections { .. } => shared.clone().with("tC", empty()).with("uPx", Vec2::ZERO),
            Pass::Temporal => Uniforms::new().with("tC", empty()).with("tH", empty()).with("uRe", 0),
            Pass::MotionBlur => Uniforms::new().with("tC", empty()).with("uMb", 0),
            Pass::Mix(_) => Uniforms::new().with("tC", empty()),
            Pass::Final(_) => final_uniforms(shared),
            Pass::OcclusionBlur
            | Pass::ShaftsBlur
            | Pass::IndirectBlur
            | Pass::BloomDownsample { .. }
            | Pass::BloomUpsample
            | Pass::BloomAverage
            | Pass::WideBloom
            | Pass::Starburst => blur(),
        }
    }
}

fn final_uniforms(shared: &Uniforms) -> Uniforms {
    let empty = || UniformValue::Texture(None);
    let mut uniforms = Uniforms::new()
        .with("tC", empty())
        .with("tB", empty())
        .with("tB2", empty())
        .with("uB2", NOWHERE)
        .with("tST", empty())
        .with("tEv", empty())
        .with("uGhi", Vec3::ZERO)
        .with("uGsh", Vec3::ZERO)
        .with("uSat", 1)
        .with("uExp", 1)
        .with("uBl", 0)
        .with("uT2", 0)
        .with("uSh", 0)
        .with("uTint", Vec3::ONE)
        .with("uLn", Vec3::ZERO)
        .with("uFg", Vec3::ONE)
        .with("uFl", Vec3::ZERO)
        .with("uFk", NOWHERE)
        .with("uPx", Vec2::ZERO);
    for name in ["uDrop", "tDrop"] {
        if let Some(uniform) = shared.get(name) {
            uniforms.insert(name, uniform.clone());
        }
    }
    uniforms
}

/// Материал прохода и значения, которые ему меняют.
#[derive(Clone, Debug)]
pub(super) struct PassMaterial {
    pub key: MaterialKey,
    pub uniforms: Uniforms,
    /// в каком кадре его впервые спросили
    asked: Option<u64>,
}

/// Место, где проход держит прежний материал, пока новый собирается.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Mix,
    Final,
}

/// Материалы проходов: собираются по первой просьбе и больше не пересобираются.
#[derive(Debug)]
pub(super) struct PassMaterials {
    shared: Uniforms,
    known: HashMap<Pass, PassMaterial>,
    kept: [Option<Pass>; 2],
    turn: u64,
}

impl PassMaterials {
    pub fn new(shared: &Uniforms) -> Self {
        Self { shared: shared.clone(), known: HashMap::new(), kept: [None; 2], turn: 0 }
    }

    pub fn end_frame(&mut self) {
        self.turn += 1;
    }

    fn entry(&mut self, store: &mut Store, common: &PostUniforms, pass: Pass) -> &mut PassMaterial {
        self.known.entry(pass).or_insert_with(|| {
            let [vertex, fragment] = pass.shaders();
            let mut uniforms = common.all().clone();
            uniforms.extend(&pass.own_uniforms(&self.shared));
            let mut material = Material::new(vertex, fragment).with_uniforms(uniforms.clone()).flat();
            if pass == Pass::BloomUpsample {
                let one = BlendFactor::One;
                let blend = Blend { source: one, target: one, operation: BlendOperation::Add, alpha: None };
                material.blending = Blending::Custom(blend);
                material.is_transparent = true;
            }
            PassMaterial { key: store.add_material(material), uniforms, asked: None }
        })
    }

    pub fn get(&mut self, store: &mut Store, common: &PostUniforms, pass: Pass) -> PassMaterial {
        self.entry(store, common, pass).clone()
    }

    /// Можно ли уже рисовать этим проходом. Первый вопрос отдаёт шейдер на разбор, ответ будет в следующем кадре.
    pub fn is_ready(&mut self, paint: &mut Paint, common: &PostUniforms, pass: Pass) -> bool {
        let turn = self.turn;
        let material = self.entry(paint.store, common, pass);
        if let Some(asked) = material.asked {
            return asked < turn;
        }
        material.asked = Some(turn);
        let key = material.key;
        paint.screen.warm(paint.renderer, paint.store, key);
        false
    }

    /// Новый материал, если готов, иначе прежний.
    pub fn keep_ready(&mut self, paint: &mut Paint, common: &PostUniforms, slot: Slot, pass: Pass) -> PassMaterial {
        let is_ready = self.is_ready(paint, common, pass);
        let kept = match self.kept[slot as usize] {
            Some(kept) if !is_ready => kept,
            _ => pass,
        };
        self.kept[slot as usize] = Some(kept);
        self.get(paint.store, common, kept)
    }
}

/// Чем рисуют проходы.
pub(super) struct Paint<'a> {
    pub renderer: &'a mut Renderer,
    pub store: &'a mut Store,
    pub screen: &'a ScreenPass,
    #[cfg(test)]
    pub trace: &'a mut super::trace::Trace,
}

impl Paint<'_> {
    pub fn fresh(&mut self, material: &PassMaterial, target: Option<gpu::scene::TargetKey>) {
        #[cfg(test)]
        self.trace.note(self.store, material, target, true);
        self.screen.draw_fresh(self.renderer, self.store, material.key, target);
    }

    pub fn over(&mut self, material: &PassMaterial, target: gpu::scene::TargetKey) {
        #[cfg(test)]
        self.trace.note(self.store, material, Some(target), false);
        self.screen.draw(self.renderer, self.store, material.key, Some(target));
    }
}
