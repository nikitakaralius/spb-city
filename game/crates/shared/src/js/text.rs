/// `String(x)`: кратчайшая запись, от 1e21 и до 1e-7 со степенью.
pub fn to_text(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    if x.is_infinite() {
        return format!("{sign}Infinity");
    }
    let shortest = format!("{:e}", x.abs());
    let digits = shortest.bytes().take_while(|&byte| byte != b'e').filter(u8::is_ascii_digit).count();
    // из двух одинаково близких записей V8 берёт чётную
    let scientific = format!("{:.*e}", digits - 1, x.abs());
    let (mantissa, power) = scientific.split_once('e').unwrap();
    let digits = mantissa.replace('.', "");
    let point = power.parse::<i32>().unwrap() + 1;
    let count = digits.len() as i32;
    let body = match point {
        22.. | ..=-6 => {
            let (first, rest) = digits.split_at(1);
            let dot = if rest.is_empty() { "" } else { "." };
            let plus = if point > 0 { "+" } else { "" };
            format!("{first}{dot}{rest}e{plus}{}", point - 1)
        }
        ..=0 => format!("0.{}{digits}", "0".repeat(-point as usize)),
        _ if point >= count => format!("{digits}{}", "0".repeat((point - count) as usize)),
        _ => {
            let (whole, rest) = digits.split_at(point as usize);
            format!("{whole}.{rest}")
        }
    };
    format!("{sign}{body}")
}

/// `x.toFixed(digits)`: ровная половина округляется от нуля.
pub fn to_fixed(x: f64, digits: usize) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return to_text(x);
    }
    let size = x.abs();
    let body = round_half_up(size, digits);
    if x < 0.0 { format!("-{body}") } else { body }
}

fn round_half_up(size: f64, digits: usize) -> String {
    let is_short = (size * f64::powi(2.0, digits as i32 + 1)).fract() == 0.0;
    let longer = format!("{size:.*}", digits + 1);
    if !is_short || !longer.ends_with('5') {
        return format!("{size:.digits$}");
    }
    let mut text: Vec<u8> = longer.trim_end_matches('5').as_bytes().to_vec();
    text.extend(std::iter::repeat_n(b'5', longer.len() - text.len() - 1));
    let mut carry = true;
    for cell in text.iter_mut().rev().filter(|cell| cell.is_ascii_digit()) {
        if !carry {
            break;
        }
        carry = *cell == b'9';
        *cell = if carry { b'0' } else { *cell + 1 };
    }
    if carry {
        text.insert(0, b'1');
    }
    let text = String::from_utf8(text).unwrap();
    text.strip_suffix('.').map_or(text.clone(), str::to_string)
}
