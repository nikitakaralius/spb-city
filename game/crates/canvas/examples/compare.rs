//! Повторяет вызовы старой игры на своём холсте и сравнивает с пикселями Chrome.
//!
//! `node game/tools/canvas-samples.ts`, потом `cargo run --release -p canvas --example compare [--builtin] [часть имени]`.
//! Картинки «Chrome, своё, разница» ложатся в `game/reference/canvas/seen`.

use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::time::Instant;

use canvas::{Blend, Canvas, Gradient, ImageData, LineCap, LineJoin, Smoothing, Studio, Style, TextAlign, TextBaseline};
use serde_json::Value;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference/canvas");
    let words: Vec<String> = std::env::args().skip(1).collect();
    let is_builtin = words.iter().any(|word| word == "--builtin");
    let wanted = words.iter().find(|word| !word.starts_with("--"));
    let studio = if is_builtin { Studio::with_builtin_fonts() } else { Studio::new() };
    std::fs::create_dir_all(folder.join("seen"))?;
    println!("{:<44}{:>10}{:>10}{:>10}{:>9}", "образец", "среднее", ">32, %", ">96, %", "мс");
    let mut files: Vec<_> = std::fs::read_dir(&folder)?.filter_map(|file| Some(file.ok()?.path())).collect();
    files.sort();
    for path in files.iter().filter(|path| path.extension().is_some_and(|extension| extension == "json")) {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if wanted.is_some_and(|word| !name.contains(word.as_str())) {
            continue;
        }
        let sample: Value = serde_json::from_slice(&std::fs::read(path)?)?;
        let size = |side: &str| sample[side].as_u64().unwrap_or_default() as u32;
        let chrome = ImageData { width: size("width"), height: size("height"), data: std::fs::read(path.with_extension("rgba"))? };

        let started = Instant::now();
        let own = replay(&studio, sample["calls"].as_array().ok_or("нет вызовов")?);
        let time = started.elapsed().as_secs_f64() * 1000.0;

        let difference: Vec<u32> = own.data.chunks(4).zip(chrome.data.chunks(4)).map(|(own, chrome)| distance(own, chrome)).collect();
        let share = |limit: u32| difference.iter().filter(|&&value| value > limit).count() as f64 * 100.0 / difference.len() as f64;
        let mean = difference.iter().sum::<u32>() as f64 / difference.len() as f64;
        println!("{name:<44}{mean:>10.3}{:>10.3}{:>10.3}{time:>9.1}", share(32), share(96));
        std::fs::write(folder.join("seen").join(format!("{name}.png")), side_by_side(&studio, &chrome, &own, &difference))?;
    }
    Ok(())
}

/// Самое большое расхождение каналов на сером фоне: у прозрачной точки цвет не важен.
fn distance(own: &[u8], chrome: &[u8]) -> u32 {
    let over = |pixel: &[u8], channel: usize| (i32::from(pixel[channel]) - 128) * i32::from(pixel[3]) / 255;
    let colors = (0..3).map(|channel| over(own, channel).abs_diff(over(chrome, channel)));
    colors.chain([u32::from(own[3].abs_diff(chrome[3]))]).max().unwrap_or_default()
}

fn side_by_side(studio: &Studio, chrome: &ImageData, own: &ImageData, difference: &[u32]) -> Vec<u8> {
    let (width, height) = (chrome.width, chrome.height);
    let is_wide = width > height;
    let data = difference.iter().flat_map(|&value| [255, 255 - value as u8, 255 - value as u8, 255]).collect();
    let mut sheet = if is_wide { studio.canvas(width, height * 3) } else { studio.canvas(width * 3, height) };
    sheet.set_fill_style("#808080");
    sheet.fill_rect(0.0, 0.0, f64::from(sheet.width()), f64::from(sheet.height()));
    for (i, image) in [chrome, own, &ImageData { width, height, data }].into_iter().enumerate() {
        let mut part = studio.canvas(width, height);
        part.put_image_data(image, 0, 0);
        let i = i as f64;
        let (x, y) = if is_wide { (0.0, i * f64::from(height)) } else { (i * f64::from(width), 0.0) };
        sheet.draw_image(&part, x, y);
    }
    sheet.to_png().unwrap_or_default()
}

fn replay(studio: &Studio, calls: &[Value]) -> ImageData {
    let mut canvases: HashMap<u64, Canvas> = HashMap::new();
    let mut gradients: Vec<Gradient> = Vec::new();
    let mut last = 0;
    for call in calls {
        let call = call.as_array().expect("вызов это список");
        let (id, name, arguments) = (call[0].as_u64().expect("номер холста"), call[1].as_str().expect("имя"), &call[2..]);
        let n: Vec<f64> = arguments.iter().filter_map(Value::as_f64).collect();
        if name == "stop" {
            gradients[id as usize].add_color_stop(n[0], arguments[1].as_str().expect("цвет"));
            continue;
        }
        if name == "new" {
            canvases.insert(id, studio.canvas(n[0] as u32, n[1] as u32));
            continue;
        }
        if name == "drawImage" {
            let mut canvas = canvases.remove(&id).expect("холст создан");
            let image = &canvases[&arguments[0]["canvas"].as_u64().expect("картинка это холст")];
            match *n.as_slice() {
                [x, y] => canvas.draw_image(image, x, y),
                [x, y, width, height] => canvas.draw_image_scaled(image, x, y, width, height),
                [sx, sy, sw, sh, x, y, width, height] => canvas.draw_image_part(image, [sx, sy, sw, sh], [x, y, width, height]),
                _ => panic!("drawImage: {n:?}"),
            }
            canvases.insert(id, canvas);
            last = id;
            continue;
        }
        let canvas = canvases.get_mut(&id).expect("холст создан");
        if name == "createLinearGradient" {
            gradients.push(canvas.create_linear_gradient(n[0], n[1], n[2], n[3]));
            continue;
        }
        last = id;
        run(canvas, name, arguments, &n, &gradients);
    }
    canvases[&last].image_data()
}

fn run(canvas: &mut Canvas, name: &str, arguments: &[Value], n: &[f64], gradients: &[Gradient]) {
    let first = arguments.first().map(|value| value.as_str().map_or_else(|| value.to_string(), String::from)).unwrap_or_default();
    let word = first.as_str();
    // надписью бывает и число
    let n = if name.ends_with("Text") { &n[n.len() + 1 - arguments.len()..] } else { n };
    let style = || match arguments[0]["gradient"].as_u64() {
        Some(id) => Style::from(&gradients[id as usize]),
        None => Style::from(word),
    };
    match (name, n) {
        ("resize", &[width, height]) => canvas.resize(width as u32, height as u32),
        ("save", _) => canvas.save(),
        ("restore", _) => canvas.restore(),
        ("translate", &[x, y]) => canvas.translate(x, y),
        ("rotate", &[angle]) => canvas.rotate(angle),
        ("scale", &[x, y]) => canvas.scale(x, y),
        ("setTransform", &[a, b, c, d, e, f]) => canvas.set_transform(a, b, c, d, e, f),
        ("globalAlpha", &[alpha]) => canvas.set_global_alpha(alpha),
        ("lineWidth", &[width]) => canvas.set_line_width(width),
        ("beginPath", _) => canvas.begin_path(),
        ("closePath", _) => canvas.close_path(),
        ("moveTo", &[x, y]) => canvas.move_to(x, y),
        ("lineTo", &[x, y]) => canvas.line_to(x, y),
        ("quadraticCurveTo", &[cx, cy, x, y]) => canvas.quadratic_curve_to(cx, cy, x, y),
        ("bezierCurveTo", &[a, b, c, d, x, y]) => canvas.bezier_curve_to(a, b, c, d, x, y),
        ("rect", &[x, y, width, height]) => canvas.rect(x, y, width, height),
        ("roundRect", &[x, y, width, height, radius]) => canvas.round_rect(x, y, width, height, radius),
        ("arc", &[x, y, radius, start, end, ..]) if arguments.get(5).is_some_and(|flag| *flag == true || *flag == 1) => {
            canvas.arc_counterclockwise(x, y, radius, start, end);
        }
        ("arc", &[x, y, radius, start, end]) => canvas.arc(x, y, radius, start, end),
        ("ellipse", &[x, y, across, down, turn, start, end]) => canvas.ellipse(x, y, across, down, turn, start, end),
        ("fill", _) if word == "evenodd" => canvas.fill_even_odd(),
        ("fill", _) => canvas.fill(),
        ("clip", _) if word == "evenodd" => canvas.clip_even_odd(),
        ("clip", _) => canvas.clip(),
        ("stroke", _) => canvas.stroke(),
        ("fillRect", &[x, y, width, height]) => canvas.fill_rect(x, y, width, height),
        ("strokeRect", &[x, y, width, height]) => canvas.stroke_rect(x, y, width, height),
        ("clearRect", &[x, y, width, height]) => canvas.clear_rect(x, y, width, height),
        ("fillText", &[x, y]) => canvas.fill_text(word, x, y),
        ("fillText", &[x, y, max_width]) => canvas.fill_text_within(word, x, y, max_width),
        ("strokeText", &[x, y]) => canvas.stroke_text(word, x, y),
        ("setLineDash", _) => {
            let dash: Vec<f64> = arguments[0].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
            canvas.set_line_dash(&dash);
        }
        ("fillStyle", _) => canvas.set_fill_style(style()),
        ("strokeStyle", _) => canvas.set_stroke_style(style()),
        ("font", _) => canvas.set_font(word),
        ("lineCap", _) => {
            canvas.set_line_cap(pick(word, &[("butt", LineCap::Butt), ("round", LineCap::Round), ("square", LineCap::Square)]))
        }
        ("lineJoin", _) => {
            canvas.set_line_join(pick(word, &[("miter", LineJoin::Miter), ("round", LineJoin::Round), ("bevel", LineJoin::Bevel)]))
        }
        ("textAlign", _) => {
            canvas.set_text_align(pick(word, &[("left", TextAlign::Left), ("center", TextAlign::Center), ("right", TextAlign::Right)]));
        }
        ("textBaseline", _) => {
            canvas.set_text_baseline(pick(word, &[("alphabetic", TextBaseline::Alphabetic), ("middle", TextBaseline::Middle)]));
        }
        ("globalCompositeOperation", _) => {
            canvas.set_global_composite_operation(pick(word, &[("source-over", Blend::SourceOver), ("lighten", Blend::Lighten)]));
        }
        ("imageSmoothingQuality", _) => {
            canvas.set_image_smoothing_quality(pick(word, &[("low", Smoothing::Low), ("high", Smoothing::High)]))
        }
        _ => panic!("незнакомый вызов {name} {arguments:?}"),
    }
}

fn pick<T: Copy>(word: &str, known: &[(&str, T)]) -> T {
    known.iter().find(|(name, _)| *name == word).unwrap_or_else(|| panic!("незнакомое слово {word}")).1
}
