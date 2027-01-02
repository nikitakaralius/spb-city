//! Простые фигуры, у которых цвет каждой точки известен заранее. Шрифты только зашитые в программу.

use std::f64::consts::PI;

use canvas::{Blend, Canvas, Studio, TextAlign, TextBaseline};

fn canvas(width: u32, height: u32) -> Canvas {
    Studio::with_builtin_fonts().canvas(width, height)
}

fn pixel(canvas: &Canvas, x: i32, y: i32) -> [u8; 4] {
    let data = canvas.get_image_data(x, y, 1, 1).data;
    [data[0], data[1], data[2], data[3]]
}

/// Крайние непустые столбцы и строки: слева, сверху, справа, снизу.
fn bounds(canvas: &Canvas) -> [u32; 4] {
    let mut bounds = [u32::MAX, u32::MAX, 0, 0];
    for (i, pixel) in canvas.image_data().data.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (i as u32 % canvas.width(), i as u32 / canvas.width());
        if pixel[3] > 0 {
            bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)];
        }
    }
    bounds
}

#[test]
fn залить_прямоугольник_края_по_точкам_красит_ровно_его() {
    // Arrange
    let mut canvas = canvas(8, 8);
    canvas.set_fill_style("#1d3f7a");

    // Act
    canvas.fill_rect(2.0, 3.0, 4.0, 2.0);

    // Assert
    assert_eq!(bounds(&canvas), [2, 3, 5, 4]);
    assert_eq!(pixel(&canvas, 2, 3), [0x1d, 0x3f, 0x7a, 255]);
}

#[test]
fn залить_прямоугольник_край_посреди_точки_красит_её_наполовину() {
    // Arrange
    let mut canvas = canvas(4, 4);

    // Act
    canvas.fill_rect(1.5, 1.0, 1.5, 1.0);

    // Assert
    assert!(pixel(&canvas, 1, 1)[3].abs_diff(128) <= 2);
    assert_eq!(pixel(&canvas, 2, 1), [0, 0, 0, 255]);
}

#[test]
fn залить_полупрозрачным_поверх_цвета_смешивает() {
    // Arrange
    let mut canvas = canvas(2, 2);
    canvas.set_fill_style("#fff");
    canvas.fill_rect(0.0, 0.0, 2.0, 2.0);
    canvas.set_fill_style("rgba(0, 0, 0, 0.5)");
    canvas.set_global_alpha(0.5);

    // Act
    canvas.fill_rect(0.0, 0.0, 2.0, 2.0);

    // Assert
    let [red, green, blue, alpha] = pixel(&canvas, 1, 1);
    assert!(red.abs_diff(191) <= 1 && red == green && green == blue);
    assert_eq!(alpha, 255);
}

#[test]
fn стереть_прямоугольник_после_заливки_оставляет_прозрачное() {
    // Arrange
    let mut canvas = canvas(4, 4);
    canvas.fill_rect(0.0, 0.0, 4.0, 4.0);

    // Act
    canvas.clear_rect(1.0, 1.0, 2.0, 2.0);

    // Assert
    assert_eq!(pixel(&canvas, 1, 1), [0; 4]);
    assert_eq!(pixel(&canvas, 0, 0), [0, 0, 0, 255]);
}

#[test]
fn обвести_прямоугольник_чётная_толщина_ложится_по_обе_стороны() {
    // Arrange
    let mut canvas = canvas(10, 10);
    canvas.set_line_width(2.0);

    // Act
    canvas.stroke_rect(3.0, 3.0, 4.0, 4.0);

    // Assert
    assert_eq!(bounds(&canvas), [2, 2, 7, 7]);
    assert_eq!(pixel(&canvas, 5, 5)[3], 0);
}

#[test]
fn обвести_линию_пунктиром_чередует_штрихи_и_пропуски() {
    // Arrange
    let mut canvas = canvas(12, 2);
    canvas.set_line_width(2.0);
    canvas.set_line_dash(&[3.0, 2.0]);
    canvas.move_to(0.0, 1.0);
    canvas.line_to(12.0, 1.0);

    // Act
    canvas.stroke();

    // Assert
    let row: Vec<bool> = (0..12).map(|x| pixel(&canvas, x, 0)[3] > 128).collect();
    assert_eq!(row, [3, 2, 3, 2, 2].iter().enumerate().flat_map(|(i, &n)| vec![i % 2 == 0; n]).collect::<Vec<_>>());
}

#[test]
fn залить_по_чётности_вложенные_прямоугольники_оставляет_дыру() {
    // Arrange
    let mut canvas = canvas(6, 6);
    canvas.rect(0.0, 0.0, 6.0, 6.0);
    canvas.rect(2.0, 2.0, 2.0, 2.0);

    // Act
    canvas.fill_even_odd();

    // Assert
    assert_eq!(pixel(&canvas, 2, 2)[3], 0);
    assert_eq!(pixel(&canvas, 1, 1)[3], 255);
}

#[test]
fn отсечь_затем_восстановить_ограничивает_только_до_восстановления() {
    // Arrange
    let mut canvas = canvas(6, 2);
    canvas.save();
    canvas.begin_path();
    canvas.rect(0.0, 0.0, 2.0, 2.0);
    canvas.clip();
    canvas.set_fill_style("#f00");
    canvas.fill_rect(0.0, 0.0, 6.0, 1.0);

    // Act
    canvas.restore();
    canvas.fill_rect(0.0, 1.0, 6.0, 1.0);

    // Assert
    assert_eq!(pixel(&canvas, 1, 0), [255, 0, 0, 255]);
    assert_eq!(pixel(&canvas, 3, 0), [0; 4]);
    assert_eq!(pixel(&canvas, 5, 1), [0, 0, 0, 255]);
}

#[test]
fn дуга_против_часовой_от_нуля_до_полного_круга_рисует_круг() {
    // Arrange
    let mut canvas = canvas(10, 10);
    canvas.arc_counterclockwise(5.0, 5.0, 4.0, 0.0, PI * 2.0);

    // Act
    canvas.fill();

    // Assert
    assert_eq!(bounds(&canvas), [1, 1, 8, 8]);
    assert_eq!(pixel(&canvas, 5, 5)[3], 255);
}

#[test]
fn дуга_на_половину_круга_красит_нижнюю_половину() {
    // Arrange
    let mut canvas = canvas(10, 10);
    canvas.arc(5.0, 5.0, 4.0, 0.0, PI);

    // Act
    canvas.fill();

    // Assert
    assert_eq!(pixel(&canvas, 5, 7)[3], 255);
    assert_eq!(pixel(&canvas, 5, 2)[3], 0);
}

#[test]
fn градиент_от_чёрного_к_белому_посередине_серый() {
    // Arrange
    let mut canvas = canvas(100, 1);
    let mut gradient = canvas.create_linear_gradient(0.0, 0.0, 100.0, 0.0);
    gradient.add_color_stop(0.0, "#000");
    gradient.add_color_stop(1.0, "#fff");
    canvas.set_fill_style(&gradient);

    // Act
    canvas.fill_rect(0.0, 0.0, 100.0, 1.0);

    // Assert
    assert!(pixel(&canvas, 0, 0)[0] <= 3);
    assert!(pixel(&canvas, 50, 0)[0].abs_diff(128) <= 2);
    assert!(pixel(&canvas, 99, 0)[0] >= 252);
}

#[test]
fn режим_lighten_берёт_больший_канал() {
    // Arrange
    let mut canvas = canvas(1, 1);
    canvas.set_fill_style("rgb(200, 20, 50)");
    canvas.fill_rect(0.0, 0.0, 1.0, 1.0);
    canvas.set_global_composite_operation(Blend::Lighten);
    canvas.set_fill_style("rgb(100, 120, 40)");

    // Act
    canvas.fill_rect(0.0, 0.0, 1.0, 1.0);

    // Assert
    assert_eq!(pixel(&canvas, 0, 0), [200, 120, 50, 255]);
}

#[test]
fn сдвиг_поворот_и_растяжение_применяются_по_порядку() {
    // Arrange
    let mut canvas = canvas(10, 10);
    canvas.translate(8.0, 2.0);
    canvas.rotate(PI / 2.0);
    canvas.scale(2.0, 3.0);

    // Act
    canvas.fill_rect(0.0, 0.0, 2.0, 1.0);

    // Assert
    assert_eq!(pixel(&canvas, 6, 4)[3], 255);
    assert_eq!(pixel(&canvas, 4, 4)[3], 0);
    assert_eq!(pixel(&canvas, 6, 7)[3], 0);
}

#[test]
fn нарисовать_часть_картинки_переносит_нужные_точки() {
    // Arrange
    let mut image = canvas(4, 4);
    image.set_fill_style("#f00");
    image.fill_rect(2.0, 2.0, 2.0, 2.0);
    let mut canvas = canvas(6, 6);

    // Act
    canvas.draw_image_part(&image, [2.0, 2.0, 2.0, 2.0], [1.0, 1.0, 4.0, 4.0]);

    // Assert
    assert_eq!(bounds(&canvas), [1, 1, 4, 4]);
    assert_eq!(pixel(&canvas, 1, 1), [255, 0, 0, 255]);
}

#[test]
fn положить_точки_и_забрать_возвращает_те_же() {
    // Arrange
    let mut canvas = canvas(3, 3);
    let mut image = canvas.get_image_data(0, 0, 2, 2);
    image.data = [[10, 20, 30, 255]; 4].concat();

    // Act
    canvas.put_image_data(&image, 1, 1);

    // Assert
    assert_eq!(canvas.get_image_data(1, 1, 2, 2), image);
    assert_eq!(pixel(&canvas, 0, 0), [0; 4]);
}

#[test]
fn изменить_размер_очищает_и_сбрасывает_состояние() {
    // Arrange
    let mut canvas = canvas(4, 4);
    canvas.set_fill_style("#f00");
    canvas.translate(2.0, 2.0);
    canvas.fill_rect(0.0, 0.0, 2.0, 2.0);

    // Act
    canvas.resize(5, 3);

    // Assert
    assert_eq!((canvas.width(), canvas.height()), (5, 3));
    assert!(canvas.image_data().data.iter().all(|&byte| byte == 0));
    canvas.fill_rect(0.0, 0.0, 1.0, 1.0);
    assert_eq!(pixel(&canvas, 0, 0), [0, 0, 0, 255]);
}

#[test]
fn написать_по_центру_ложится_симметрично() {
    // Arrange
    let mut canvas = canvas(200, 60);
    canvas.set_font("700 40px Arial");
    canvas.set_text_align(TextAlign::Center);
    canvas.set_text_baseline(TextBaseline::Middle);

    // Act
    canvas.fill_text("НОН", 100.0, 30.0);

    // Assert
    let [left, top, right, bottom] = bounds(&canvas);
    assert!((left + right).abs_diff(199) <= 2);
    assert!(top > 5 && bottom < 55);
}

#[test]
fn написать_в_узкое_место_сжимает_буквы() {
    // Arrange
    let mut canvas = canvas(300, 60);
    canvas.set_font("700 40px Arial");

    // Act
    canvas.fill_text_within("Гостиница", 0.0, 45.0, 90.0);

    // Assert
    let width = canvas.measure_text("Гостиница");
    assert!(width > 180.0);
    let [_, _, right, _] = bounds(&canvas);
    assert!((85..=91).contains(&right));
}

#[test]
fn написать_зашитым_шрифтом_знает_кириллицу_и_звёздочку() {
    // Arrange
    let mut canvas = canvas(1, 1);
    canvas.set_font("400 20px \"Нет Такого\", sans-serif");

    // Act
    let widths = ["Ж", "ё", "№", "★"].map(|text| canvas.measure_text(text));

    // Assert
    assert!(widths.iter().all(|&width| width > 5.0), "{widths:?}");
}

#[test]
fn залить_буквы_светлым_края_плотнее_чем_тёмным() {
    // Arrange
    let ink = |color: &str| {
        let mut canvas = canvas(200, 40);
        canvas.set_font("16px Arial");
        canvas.set_fill_style(color);
        canvas.fill_text("Садовая улица", 5.0, 25.0);
        canvas.image_data().data.as_chunks::<4>().0.iter().map(|pixel| u64::from(pixel[3])).sum::<u64>()
    };

    // Act
    let (dark, light) = (ink("#000"), ink("#fff"));

    // Assert
    assert!(light > dark);
}
