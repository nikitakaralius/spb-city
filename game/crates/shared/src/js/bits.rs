pub fn high(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}

pub fn low(x: f64) -> i32 {
    x.to_bits() as i32
}

pub fn with_high(x: f64, high: i32) -> f64 {
    f64::from_bits(u64::from(high as u32) << 32 | x.to_bits() & 0xffff_ffff)
}

pub fn with_low_zero(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & 0xffff_ffff_0000_0000)
}
