use std::collections::HashMap;

use crate::battle::bots::point::Point;

/// Клетка сетки в метрах. То же число в client/scripts/battlefields/ground.ts.
pub const CELL: f32 = 1.5;
/// Дома для пуль и машин хранятся мельче: столько точек на сторону клетки.
const FINE: usize = 3;
const BUCKET: f32 = 24.0;

/// Чёрно-белая картинка по биту на точку.
pub struct Picture(Vec<u64>);

impl Picture {
    fn new(width: usize) -> Self {
        Self(vec![0; (width * width).div_ceil(64)])
    }

    pub fn get(&self, index: usize) -> bool {
        self.0[index / 64] >> (index % 64) & 1 == 1
    }

    fn flip(&mut self, index: usize) {
        self.0[index / 64] ^= 1 << (index % 64);
    }
}

/// Полотно моста или эстакады.
#[derive(Debug, Clone, Copy)]
pub struct Deck {
    pub from: Point,
    pub to: Point,
    pub low: f32,
    pub high: f32,
    /// Половина ширины.
    pub half: f32,
}

/// Машина у тротуара. В неё не садятся, но сквозь неё и не ходят.
#[derive(Debug, Clone, Copy)]
pub struct Still {
    pub place: Point,
    pub yaw: f32,
}

#[derive(Debug, Clone)]
pub struct Street {
    pub kind: u8,
    pub width: f32,
    pub points: Vec<Point>,
}

/// Где в клетке боя стоит ящик. Сюда попали только те, до которых можно дойти.
#[derive(Debug, Clone, Copy)]
pub struct CratePlace {
    pub column: u16,
    pub row: u16,
    pub place: Point,
}

/// Вещи, разложенные по квадратам карты, чтобы не перебирать все.
pub struct Buckets<Thing>(HashMap<(i32, i32), Vec<Thing>>);

impl<Thing: Copy> Buckets<Thing> {
    /// bounds: какой прямоугольник занимает вещь, от нижнего левого угла до верхнего правого.
    pub fn new(things: impl Iterator<Item = Thing>, bounds: impl Fn(&Thing) -> (Point, Point)) -> Self {
        let mut buckets = HashMap::<_, Vec<Thing>>::new();
        for thing in things {
            let (low, high) = bounds(&thing);
            let ((left, bottom), (right, top)) = (Self::bucket(low), Self::bucket(high));
            for column in left..=right {
                for row in bottom..=top {
                    buckets.entry((column, row)).or_default().push(thing);
                }
            }
        }
        Self(buckets)
    }

    fn bucket(place: Point) -> (i32, i32) {
        ((place.x / BUCKET).floor() as i32, (place.y / BUCKET).floor() as i32)
    }

    pub fn at(&self, place: Point) -> &[Thing] {
        self.0.get(&Self::bucket(place)).map_or(&[], Vec::as_slice)
    }

    fn between(&self, (left, bottom): (i32, i32), (right, top): (i32, i32)) -> impl Iterator<Item = &Thing> {
        (left..=right)
            .flat_map(move |column| (bottom..=top).map(move |row| (column, row)))
            .filter_map(|bucket| self.0.get(&bucket))
            .flatten()
    }

    /// Вещи в квадратах, которых касается кузов. На границе одна вещь может попасться дважды.
    pub fn touching(&self, place: Point, radius: f32) -> impl Iterator<Item = &Thing> {
        let (low, high) = bounds_of(place, place, radius);
        self.between(Self::bucket(low), Self::bucket(high))
    }

    /// Вещи в квадрате места и в reach квадратах вокруг. Одна вещь может встретиться несколько раз.
    pub fn around(&self, place: Point, reach: i32) -> impl Iterator<Item = &Thing> {
        let (column, row) = Self::bucket(place);
        self.between((column - reach, row - reach), (column + reach, row + reach))
    }
}

/// Прямоугольник вокруг отрезка с запасом spare.
pub fn bounds_of(from: Point, to: Point, spare: f32) -> (Point, Point) {
    (
        Point::new(from.x.min(to.x) - spare, from.y.min(to.y) - spare),
        Point::new(from.x.max(to.x) + spare, from.y.max(to.y) + spare),
    )
}

/// Всё, что ботам надо знать о месте боя. Записано командой npm run bake.
pub struct Field {
    /// Клеток на сторону.
    pub width: usize,
    /// Нижний левый угол сетки.
    pub corner: Point,
    pub closed: Picture,
    /// Закрывает обзор.
    pub tall: Picture,
    /// Под клеткой вода.
    pub wet: Picture,
    stone: Picture,
    pub decks: Buckets<Deck>,
    pub stills: Buckets<Still>,
    pub streets: Vec<Street>,
    pub crates: Vec<CratePlace>,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn four(&mut self) -> [u8; 4] {
        let (head, rest) = self.0.split_first_chunk().expect("карта места боя обрезана");
        self.0 = rest;
        *head
    }

    fn count(&mut self) -> usize {
        u32::from_le_bytes(self.four()) as usize
    }

    fn float(&mut self) -> f32 {
        f32::from_le_bytes(self.four())
    }

    fn point(&mut self) -> Point {
        Point::new(self.float(), self.float())
    }

    fn list<Thing>(&mut self, read: impl Fn(&mut Self) -> Thing) -> Vec<Thing> {
        (0..self.count()).map(|_| read(self)).collect()
    }

    /// Длины отрезков, где точка не отличается от точки над ней, и где отличается, по очереди.
    fn picture(&mut self, width: usize) -> Picture {
        let length = self.count();
        let (packed, rest) = self.0.split_at(length);
        self.0 = rest;
        let mut picture = Picture::new(width);
        let (mut index, mut differs, mut run, mut shift) = (0, false, 0_usize, 0);
        for &byte in packed {
            run |= usize::from(byte & 127) << shift;
            shift += 7;
            if byte > 127 {
                continue;
            }
            if differs {
                (index..index + run).for_each(|index| picture.flip(index));
            }
            (index, differs, run, shift) = (index + run, !differs, 0, 0);
        }
        for index in width..width * width {
            if picture.get(index - width) {
                picture.flip(index);
            }
        }
        picture
    }
}

impl Field {
    pub fn read(bytes: &[u8]) -> Self {
        let mut reader = Reader(bytes);
        let width = reader.count();
        Self {
            width,
            corner: reader.point(),
            closed: reader.picture(width),
            tall: reader.picture(width),
            wet: reader.picture(width),
            stone: reader.picture(width * FINE),
            decks: Buckets::new(
                reader
                    .list(|reader| Deck {
                        from: reader.point(),
                        to: reader.point(),
                        low: reader.float(),
                        high: reader.float(),
                        half: reader.float(),
                    })
                    .into_iter(),
                |deck| bounds_of(deck.from, deck.to, deck.half),
            ),
            stills: Buckets::new(
                reader
                    .list(|reader| Still {
                        place: reader.point(),
                        yaw: reader.float(),
                    })
                    .into_iter(),
                |still| bounds_of(still.place, still.place, 3.0),
            ),
            streets: reader.list(|reader| {
                let points = reader.count();
                Street {
                    kind: reader.float() as u8,
                    width: reader.float(),
                    points: (0..points).map(|_| reader.point()).collect(),
                }
            }),
            crates: reader.list(|reader| CratePlace {
                column: reader.count() as u16,
                row: reader.count() as u16,
                place: reader.point(),
            }),
        }
    }

    /// Клетка сетки. None: за её краем.
    pub fn cell_at(&self, place: Point) -> Option<usize> {
        index_at(place, self.corner, CELL, self.width)
    }

    pub fn middle_of(&self, cell: usize) -> Point {
        let (column, row) = (cell % self.width, cell / self.width);
        Point::new(
            self.corner.x + (column as f32 + 0.5) * CELL,
            self.corner.y + (row as f32 + 0.5) * CELL,
        )
    }

    /// Дом или памятник, точнее, чем по клеткам.
    pub fn is_stone(&self, place: Point) -> bool {
        index_at(place, self.corner, CELL / FINE as f32, self.width * FINE).is_some_and(|index| self.stone.get(index))
    }
}

fn index_at(place: Point, corner: Point, size: f32, width: usize) -> Option<usize> {
    let (column, row) = (
        ((place.x - corner.x) / size).floor(),
        ((place.y - corner.y) / size).floor(),
    );
    let inside = |index: f32| (0.0..width as f32).contains(&index);
    (inside(column) && inside(row)).then(|| row as usize * width + column as usize)
}

/// Пустырь для тестов, на нём можно поставить что угодно.
#[cfg(test)]
impl Field {
    pub fn vacant(width: usize) -> Self {
        let mut closed = Picture::new(width);
        for index in 0..width {
            for edge in [
                index,
                (width - 1) * width + index,
                index * width,
                index * width + width - 1,
            ] {
                if !closed.get(edge) {
                    closed.flip(edge);
                }
            }
        }
        Self {
            width,
            corner: Point::new(0.0, 0.0),
            closed,
            tall: Picture::new(width),
            wet: Picture::new(width),
            stone: Picture::new(width * FINE),
            decks: Buckets(HashMap::new()),
            stills: Buckets(HashMap::new()),
            streets: Vec::new(),
            crates: Vec::new(),
        }
    }

    fn fill(&mut self, low: Point, high: Point, paint: impl Fn(&mut Self, usize)) {
        for cell in 0..self.width * self.width {
            let middle = self.middle_of(cell);
            if (low.x..high.x).contains(&middle.x) && (low.y..high.y).contains(&middle.y) {
                paint(self, cell);
            }
        }
    }

    pub fn with_house(mut self, low: Point, high: Point) -> Self {
        self.fill(low, high, |field, cell| {
            field.closed.flip(cell);
            field.tall.flip(cell);
        });
        let (size, width) = (CELL / FINE as f32, self.width * FINE);
        for index in 0..width * width {
            let (x, y) = (
                ((index % width) as f32 + 0.5) * size,
                ((index / width) as f32 + 0.5) * size,
            );
            if (low.x..high.x).contains(&x) && (low.y..high.y).contains(&y) {
                self.stone.flip(index);
            }
        }
        self
    }

    pub fn with_water(mut self, low: Point, high: Point) -> Self {
        self.fill(low, high, |field, cell| {
            field.closed.flip(cell);
            field.wet.flip(cell);
        });
        self
    }

    pub fn with_still(mut self, place: Point, yaw: f32) -> Self {
        self.stills = Buckets::new(std::iter::once(Still { place, yaw }), |still| {
            bounds_of(still.place, still.place, 3.0)
        });
        self
    }

    pub fn with_street(mut self, points: &[Point]) -> Self {
        self.streets.push(Street {
            kind: 1,
            width: 12.0,
            points: points.to_vec(),
        });
        self
    }

    pub fn with_crate(mut self, row: u16, place: Point) -> Self {
        self.crates.push(CratePlace { column: 0, row, place });
        self
    }
}
