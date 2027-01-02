//! Как материал настраивает видеокарту.

use crate::device::{DepthState, State};
use crate::scene::{Blending, Material, Side};
use wgpu::*;

/// Для наибольшего и наименьшего множители не нужны, и WebGPU требует единиц.
fn part(src_factor: BlendFactor, dst_factor: BlendFactor, operation: BlendOperation) -> BlendComponent {
    match operation {
        BlendOperation::Min | BlendOperation::Max => {
            BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation }
        }
        _ => BlendComponent { src_factor, dst_factor, operation },
    }
}

/// Как новая краска ложится на старую.
fn describe_blend(material: &Material) -> Option<BlendState> {
    use BlendFactor::{One, OneMinusSrcAlpha, SrcAlpha};
    use BlendOperation::Add;
    let source = if material.is_premultiplied { One } else { SrcAlpha };
    match material.blending {
        Blending::None => None,
        Blending::Normal if !material.is_transparent => None,
        Blending::Normal => Some(BlendState { color: part(source, OneMinusSrcAlpha, Add), alpha: part(One, OneMinusSrcAlpha, Add) }),
        Blending::Additive => Some(BlendState { color: part(source, One, Add), alpha: part(One, One, Add) }),
        Blending::Custom(blend) => {
            let (source, target, operation) = blend.alpha.unwrap_or((blend.source, blend.target, blend.operation));
            Some(BlendState { color: part(blend.source, blend.target, blend.operation), alpha: part(source, target, operation) })
        }
    }
}

fn turned(compare: CompareFunction) -> CompareFunction {
    match compare {
        CompareFunction::Less => CompareFunction::Greater,
        CompareFunction::Greater => CompareFunction::Less,
        CompareFunction::LessEqual => CompareFunction::GreaterEqual,
        CompareFunction::GreaterEqual => CompareFunction::LessEqual,
        same => same,
    }
}

/// Выключенная проверка глубины в WebGL выключает и запись. В depth32float глубина хранится наоборот.
fn describe_depth(material: &Material, format: TextureFormat) -> DepthState {
    let is_turned = format == TextureFormat::Depth32Float;
    let compare = if material.depth_test { material.depth_compare } else { CompareFunction::Always };
    let (factor, units) = material.polygon_offset.unwrap_or((0., 0.));
    let shift = |value: f32| {
        if value == 0. {
            0.
        } else if is_turned {
            -value
        } else {
            value
        }
    };
    DepthState {
        format,
        write: material.depth_test && material.depth_write,
        compare: if is_turned { turned(compare) } else { compare },
        bias: shift(units) as i32,
        slope: shift(factor).to_bits(),
    }
}

pub fn describe_state(material: &Material, color: TextureFormat, depth: Option<TextureFormat>, samples: u32) -> State {
    // 32-битные числа видеокарта не смешивает
    let is_precise = matches!(color, TextureFormat::R32Float | TextureFormat::Rg32Float | TextureFormat::Rgba32Float);
    State {
        color,
        blend: if is_precise { None } else { describe_blend(material) },
        writes_color: material.color_write,
        depth: depth.map(|format| describe_depth(material, format)),
        samples,
        cull: match material.side {
            Side::Front => Some(Face::Back),
            Side::Back => Some(Face::Front),
            Side::Double => None,
        },
        is_mirrored: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lifted() -> Material {
        Material::new("", "").with(|material| material.polygon_offset = Some((-3., -12.)))
    }

    #[test]
    fn describe_depth_near_is_one_turns_compare_and_shift() {
        // Arrange
        let material = lifted();

        // Act
        let depth = describe_depth(&material, TextureFormat::Depth32Float);

        // Assert
        assert_eq!((depth.write, depth.compare, depth.bias, f32::from_bits(depth.slope)), (true, CompareFunction::GreaterEqual, 12, 3.));
    }

    #[test]
    fn describe_depth_shadow_map_keeps_compare_and_shift() {
        // Arrange
        let material = lifted();

        // Act
        let depth = describe_depth(&material, TextureFormat::Depth16Unorm);

        // Assert
        assert_eq!((depth.write, depth.compare, depth.bias, f32::from_bits(depth.slope)), (true, CompareFunction::LessEqual, -12, -3.));
    }

    #[test]
    fn describe_blend_custom_max_takes_ones() {
        // Arrange
        let blend =
            crate::scene::Blend { source: BlendFactor::SrcAlpha, target: BlendFactor::Zero, operation: BlendOperation::Max, alpha: None };
        let material = Material::new("", "").with(|material| material.blending = Blending::Custom(blend));

        // Act
        let state = describe_blend(&material).unwrap();

        // Assert
        let ones = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Max };
        assert_eq!(state, BlendState { color: ones, alpha: ones });
    }
}
