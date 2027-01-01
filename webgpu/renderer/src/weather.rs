//! Капли, брызги и снежинки: их место считает шейдер, здесь только случайные зёрна и сколько их рисовать.

use crate::materials::{Kind, Materials};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::*;

const DROPS: usize = 5200;
const SPLASHES: usize = 700;
const FLAKES: usize = 30_000;
/// На слабом компьютере игра рисует не всё.
const SHARE: f32 = 0.55;
const SNOW_SHARE: f32 = 0.6;
const NEAR_SPLASHES: u32 = 320;

pub struct Weather {
    drops: Buffer,
    splashes: Buffer,
    flakes: Buffer,
    squares: Buffer,
}

/// Сколько чего рисовать в эту погоду.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Amounts {
    pub drops: u32,
    pub splashes: u32,
    pub flakes: u32,
}

impl Amounts {
    pub fn new(pour: f32, snow: f32, is_winter: bool, height: f32) -> Self {
        let is_low = height < 700.;
        Self {
            drops: if pour > 0.02 && is_low { (DROPS as f32 * SHARE * pour).round() as u32 } else { 0 },
            splashes: if pour > 0.1 && height < 14. { NEAR_SPLASHES } else { 0 },
            flakes: if is_winter && is_low { (SNOW_SHARE * (5600. + (22_000. - 5600.) * snow)).round() as u32 } else { 0 },
        }
    }
}

/// Повторимая случайность: две съёмки рисуют один и тот же снег.
fn grains(count: usize) -> impl Iterator<Item = f32> {
    let mut state = 0x2545_F491u32;
    (0..count).map(move |_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state >> 8) as f32 / (1 << 24) as f32
    })
}

impl Weather {
    pub fn new(device: &Device) -> Self {
        let filled =
            |label, contents: &[u8], usage| device.create_buffer_init(&BufferInitDescriptor { label: Some(label), contents, usage });
        let random: Vec<f32> = grains(DROPS * 3).collect();
        let drops: Vec<[f32; 4]> =
            random.as_chunks::<3>().0.iter().flat_map(|[x, y, z]| [0., 1., 2., 3.].map(|corner| [*x, *y, *z, corner])).collect();
        let splashes: Vec<[f32; 4]> =
            (0..SPLASHES).flat_map(|i| [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)].map(|(x, y)| [x, y, 0., i as f32 + 0.5])).collect();
        let flakes: Vec<f32> = grains(FLAKES * 3).collect();
        let squares: Vec<u32> = (0..DROPS as u32).flat_map(|i| [0, 1, 2, 2, 1, 3].map(|corner| corner + i * 4)).collect();
        Self {
            drops: filled("drops", bytemuck::cast_slice(&drops), BufferUsages::VERTEX),
            splashes: filled("splashes", bytemuck::cast_slice(&splashes), BufferUsages::VERTEX),
            flakes: filled("flakes", bytemuck::cast_slice(&flakes), BufferUsages::VERTEX),
            squares: filled("squares", bytemuck::cast_slice(&squares), BufferUsages::INDEX),
        }
    }

    /// Возвращает число вызовов.
    pub fn draw(&self, pass: &mut RenderPass, materials: &Materials, amounts: Amounts) -> u32 {
        let mut calls = 0;
        if amounts.flakes > 0 {
            pass.set_pipeline(materials.get(Kind::Snow));
            pass.set_vertex_buffer(0, self.flakes.slice(..));
            pass.draw(0..4, 0..amounts.flakes);
            calls += 1;
        }
        pass.set_index_buffer(self.squares.slice(..), IndexFormat::Uint32);
        for (kind, buffer, count) in [(Kind::Rain, &self.drops, amounts.drops), (Kind::Splash, &self.splashes, amounts.splashes)] {
            if count > 0 {
                pass.set_pipeline(materials.get(kind));
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw_indexed(0..count * 6, 0, 0..1);
                calls += 1;
            }
        }
        calls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_clear_summer_day_draws_nothing() {
        let amounts = Amounts::new(0., 0., false, 2.);

        assert_eq!(amounts, Amounts { drops: 0, splashes: 0, flakes: 0 });
    }

    #[test]
    fn amounts_rain_from_the_air_has_no_splashes() {
        let amounts = Amounts::new(0.8, 0., false, 70.);

        assert_eq!(amounts, Amounts { drops: 2288, splashes: 0, flakes: 0 });
    }

    #[test]
    fn amounts_snowfall_draws_more_flakes_than_clear_winter() {
        let (clear, snowfall) = (Amounts::new(0., 0., true, 2.), Amounts::new(0., 1., true, 2.));

        assert!(snowfall.flakes > clear.flakes && clear.flakes > 0);
    }

    #[test]
    fn grains_stay_between_zero_and_one() {
        let all: Vec<f32> = grains(1000).collect();

        assert!(all.iter().all(|grain| (0. ..1.).contains(grain)));
    }
}
