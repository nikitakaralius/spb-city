use crate::screen::draw::{Brush, Frame, Icon, Ink, Shadow};
use crate::screen::layer::Face;

/// Строка с тенью и без подложки.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub text: String,
    pub ink: Ink,
}

impl Face for Label {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of(&self.text, &self.ink), self.ink.size * 1.3]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text(&self.text, 0.0, self.ink.size * 0.65, &self.ink);
    }
}

/// Слова с тенью в несколько строк не шире `room`.
#[derive(Clone, Debug, PartialEq)]
pub struct Paragraph {
    pub text: String,
    pub ink: Ink,
    pub room: f64,
    /// Высота строки в долях размера букв.
    pub line: f64,
}

impl Face for Paragraph {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let lines = ruler.wrap(&self.text, self.room, &self.ink);
        let width = lines.iter().map(|line| ruler.width_of(line, &self.ink)).fold(0.0, f64::max);
        [width, lines.len() as f64 * self.ink.size * self.line]
    }

    fn paint(&self, brush: &mut Brush) {
        for (row, text) in brush.wrap(&self.text, self.room, &self.ink).iter().enumerate() {
            brush.text(text, 0.0, (row as f64 + 0.5) * self.ink.size * self.line, &self.ink);
        }
    }
}

/// Строка на своей подложке.
#[derive(Clone, Debug, PartialEq)]
pub struct Plate {
    pub text: String,
    pub ink: Ink,
    pub ground: &'static str,
    pub padding: [f64; 2],
    pub radius: f64,
}

impl Face for Plate {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of(&self.text, &self.ink) + self.padding[0] * 2.0, self.ink.size * 1.3 + self.padding[1] * 2.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), self.radius, self.ground);
        brush.text(&self.text, self.padding[0], height / 2.0, &self.ink);
    }
}

/// Значок над местом в городе и подпись под ним.
#[derive(Clone, Debug, PartialEq)]
pub struct Beacon {
    pub icon: Icon,
    pub height: f64,
    pub gap: f64,
    pub text: String,
    pub color: &'static str,
}

impl Beacon {
    const fn ink(&self) -> Ink {
        Ink::new(13.0, 600, self.color).centered()
    }
}

impl Face for Beacon {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let icon = self.height * self.icon.size[0] / self.icon.size[1];
        [ruler.width_of(&self.text, &self.ink()).max(icon), self.height + self.gap + 13.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        let icon = self.height * self.icon.size[0] / self.icon.size[1];
        brush.icon(&self.icon, [(width - icon) / 2.0, 0.0], self.height, self.color);
        brush.text(&self.text, width / 2.0, height - 6.5, &self.ink());
    }
}
