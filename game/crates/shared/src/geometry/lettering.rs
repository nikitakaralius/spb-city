use super::{MeshBuilder, Rgb};
use crate::js;
use crate::math::length2;

/// Штрихи буквы: ломаные через пробел, точка это столбец от 0 до 4 и строка от 0 до 6.
fn letter_strokes(letter: char) -> &'static str {
    match letter {
        'А' => "0026 2640 1232",
        'Б' => "000646 00403303",
        'В' => "00063634 033341403000",
        'Г' => "000646",
        'Д' => "0040 101636 3630",
        'Е' => "46060040 0333",
        'И' => "060046 4640",
        'Й' => "060046 4640 1737",
        'К' => "0006 0346 0340",
        'Л' => "00163640",
        'М' => "0006234640",
        'Н' => "0006 4640 0343",
        'О' => "0006464000",
        'П' => "00064640",
        'Р' => "0006464303",
        'С' => "46060040",
        'Т' => "0646 2620",
        'У' => "060343 46401000",
        'Ф' => "2026 0205454202",
        'Ц' => "060040 4640",
        'Ч' => "060343 4640",
        'Ш' => "06004046 2620",
        'Ь' => "0600404303",
        'Щ' => "06005040 4046 2620",
        'Ю' => "0006 0313 1016464010",
        'Я' => "40460603 0343 1300",
        'Ж' => "0046 0640 2620",
        'З' => "06464000 1343",
        'Э' => "06464000 1343",
        '-' => "1333",
        'Ы' => "0600202303 4640",
        'Х' => "0046 0640",
        '0' => "0006464000",
        '1' => "1526 2620",
        '4' => "3036 360242",
        '7' => "06464310",
        _ => "",
    }
}

impl MeshBuilder {
    /// Надпись плоскими штрихами на стене. `origin` это середина низа, `direction` вдоль строки, `outward` наружу.
    #[allow(clippy::too_many_arguments)]
    pub fn inscription(
        &mut self,
        text: &str,
        origin: [f64; 3],
        direction: [f64; 3],
        outward: [f64; 3],
        letter_height: f64,
        material: f64,
        color: Rgb,
    ) -> &mut Self {
        if self.draws_far() && letter_height < 1.0 {
            return self.mute(|mesh| {
                mesh.inscription(text, origin, direction, outward, letter_height, material, color);
            });
        }
        let kept_small_quads = self.keeps_small_quads;
        self.keeps_small_quads |= self.draws_far();
        let letter_width = letter_height * 0.56;
        let advance = letter_width * 1.42;
        let stroke = letter_height * 0.075;
        let start = -(text.chars().count() as f64 * advance - (advance - letter_width)) / 2.0;
        let point = |along: f64, up: f64| [origin[0] + direction[0] * along, origin[1] + up, origin[2] + direction[2] * along];
        for (index, letter) in text.chars().enumerate() {
            for polyline in letter_strokes(letter).split(' ') {
                let digits: Vec<f64> = polyline.bytes().map(|digit| f64::from(digit - b'0')).collect();
                let grid: Vec<[f64; 2]> = digits
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|cell| [start + index as f64 * advance + cell[0] / 4.0 * letter_width, cell[1] / 6.0 * letter_height])
                    .collect();
                for pair in grid.windows(2) {
                    let (from, to) = (pair[0], pair[1]);
                    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                    let length = js::or(length2(dx, dy), 1.0);
                    let (extend_x, extend_y) = (dx / length * stroke * 0.9, dy / length * stroke * 0.9);
                    let (side_x, side_y) = (-dy / length * stroke, dx / length * stroke);
                    let corners = [
                        point(from[0] - extend_x - side_x, from[1] - extend_y - side_y),
                        point(to[0] + extend_x - side_x, to[1] + extend_y - side_y),
                        point(to[0] + extend_x + side_x, to[1] + extend_y + side_y),
                        point(from[0] - extend_x + side_x, from[1] - extend_y + side_y),
                    ];
                    self.face(corners, outward, material, color);
                }
            }
        }
        self.keeps_small_quads = kept_small_quads;
        self
    }
}
