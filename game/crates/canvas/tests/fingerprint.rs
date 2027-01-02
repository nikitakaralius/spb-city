//! Эталон снимает `node game/tools/canvas-fingerprint.ts` с настоящего `FakeCanvas`.

use canvas::{Blend, Canvas, LineCap, LineJoin, Smoothing, Studio, TextAlign, TextBaseline};

type Step = (fn(&mut Canvas), [u8; 28]);

#[test]
fn сверочный_холст_те_же_вызовы_то_же_число() {
    // Arrange
    let steps: [Step; 5] = [
        (
            numbers,
            [
                205, 102, 179, 89, 172, 86, 171, 85, 170, 85, 42, 21, 138, 197, 98, 177, 88, 44, 150, 203, 229, 114, 57, 156, 205, 102,
                179, 89,
            ],
        ),
        (shapes, [87, 43, 21, 138, 197, 226, 113, 184, 220, 110, 55, 27, 13, 6, 3, 1, 0, 0, 128, 192, 224, 112, 56, 28, 87, 43, 21, 138]),
        (paints, [7, 3, 129, 192, 224, 240, 248, 124, 190, 95, 175, 215, 107, 53, 26, 141, 70, 35, 17, 8, 4, 130, 193, 96, 7, 3, 129, 192]),
        (
            letters,
            [
                76, 38, 147, 201, 100, 178, 217, 236, 118, 59, 29, 142, 71, 163, 209, 104, 180, 90, 173, 214, 235, 117, 186, 93, 76, 38,
                147, 201,
            ],
        ),
        (
            images,
            [
                229, 114, 57, 156, 206, 231, 243, 121, 60, 158, 207, 231, 243, 121, 188, 94, 175, 215, 235, 245, 122, 61, 158, 79, 229,
                114, 57, 156,
            ],
        ),
    ];
    let mut ctx = Studio::fingerprint().canvas(300, 200);

    for (run, expected) in steps {
        // Act
        run(&mut ctx);

        // Assert
        assert_eq!(ctx.get_image_data(0, 0, 7, 1).data, expected);
    }
}

fn numbers(ctx: &mut Canvas) {
    ctx.set_transform(0.125, 0.0, 0.0, -0.375, -1234.565, 1e-9);
    ctx.fill_rect(-0.0, -0.001, 1.005, 2.675);
    ctx.set_line_width(2.5);
    ctx.set_global_alpha(0.3);
}

fn shapes(ctx: &mut Canvas) {
    ctx.save();
    ctx.begin_path();
    ctx.move_to(1.0, 2.0);
    ctx.line_to(3.0, 4.0);
    ctx.quadratic_curve_to(1.0, 2.0, 3.0, 4.0);
    ctx.bezier_curve_to(1.0, 2.0, 3.0, 4.0, 5.0, 6.0);
    ctx.arc(1.0, 2.0, 3.0, 0.0, 7.0);
    ctx.arc_counterclockwise(1.0, 2.0, 3.0, 0.0, 7.0);
    ctx.ellipse(1.0, 2.0, 3.0, 4.0, 0.5, 0.0, 7.0);
    ctx.rect(1.0, 2.0, 3.0, 4.0);
    ctx.round_rect(1.0, 2.0, 3.0, 4.0, 5.0);
    ctx.close_path();
    ctx.fill();
    ctx.fill_even_odd();
    ctx.clip();
    ctx.clip_even_odd();
    ctx.stroke();
    ctx.set_line_dash(&[1.0, 2.0]);
    ctx.translate(1.0, 2.0);
    ctx.rotate(0.3);
    ctx.scale(2.0, -2.0);
    ctx.stroke_rect(1.0, 2.0, 3.0, 4.0);
    ctx.clear_rect(1.0, 2.0, 3.0, 4.0);
    ctx.restore();
}

fn paints(ctx: &mut Canvas) {
    ctx.set_stroke_style("rgb(0,255,0)");
    ctx.set_fill_style("rgb(0,255,0)");
    let mut sky = ctx.create_linear_gradient(0.0, 1.0, 2.0, 3.0);
    sky.add_color_stop(0.0, "#fff");
    ctx.set_fill_style(&sky);
    ctx.set_line_join(LineJoin::Round);
    ctx.set_line_cap(LineCap::Round);
    ctx.set_global_composite_operation(Blend::Lighten);
    ctx.set_image_smoothing_quality(Smoothing::High);
}

fn letters(ctx: &mut Canvas) {
    ctx.set_font("700 25px Georgia");
    ctx.set_text_align(TextAlign::Center);
    ctx.set_text_baseline(TextBaseline::Middle);
    let width = ctx.measure_text("Булочная 😀");
    ctx.fill_text("Булочная 😀", width, 2.0);
    ctx.fill_text_within("Булочная", 1.0, 2.0, 210.0);
    ctx.stroke_text("Булочная", 1.0, 2.0);
}

fn images(ctx: &mut Canvas) {
    let image = Studio::fingerprint().canvas(8, 8);
    ctx.draw_image(&image, 1.0, 2.0);
    ctx.draw_image_scaled(&image, 1.0, 2.0, 3.0, 4.0);
    ctx.draw_image_part(&image, [1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]);
    let pixels = ctx.get_image_data(0, 0, 2, 2);
    ctx.put_image_data(&pixels, 1, 2);
    ctx.resize(1, 1);
}
