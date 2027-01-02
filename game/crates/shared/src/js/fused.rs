//! Умножение со сложением в одном выражении. Компилятор C++ на ARM сливает `a * b + c` в одну команду без промежуточного
//! округления, и V8 на маке считает именно так. Здесь то же правило: произведение ждёт сложения, и только потом округляется.
//! На других процессорах, включая веб, слияния нет, как и у V8 там.

use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy)]
pub struct N(pub f64);

/// Произведение, которое ещё не округлили.
#[derive(Clone, Copy)]
pub struct P(f64, f64);

#[inline(always)]
fn fuse(a: f64, b: f64, c: f64) -> f64 {
    if cfg!(target_arch = "aarch64") { a.mul_add(b, c) } else { a * b + c }
}

pub trait Value: Copy {
    fn v(self) -> f64;
}

impl Value for f64 {
    #[inline(always)]
    fn v(self) -> f64 {
        self
    }
}

impl Value for N {
    #[inline(always)]
    fn v(self) -> f64 {
        self.0
    }
}

impl Value for P {
    #[inline(always)]
    fn v(self) -> f64 {
        self.0 * self.1
    }
}

macro_rules! plain {
    ($($left:ty, $right:ty;)*) => {$(
        impl Add<$right> for $left {
            type Output = N;
            #[inline(always)]
            fn add(self, other: $right) -> N {
                N(self.v() + other.v())
            }
        }
        impl Sub<$right> for $left {
            type Output = N;
            #[inline(always)]
            fn sub(self, other: $right) -> N {
                N(self.v() - other.v())
            }
        }
    )*};
}

macro_rules! products {
    ($($left:ty, $right:ty;)*) => {$(
        impl Mul<$right> for $left {
            type Output = P;
            #[inline(always)]
            fn mul(self, other: $right) -> P {
                P(self.v(), other.v())
            }
        }
        impl Div<$right> for $left {
            type Output = N;
            #[inline(always)]
            fn div(self, other: $right) -> N {
                N(self.v() / other.v())
            }
        }
    )*};
}

macro_rules! product_first {
    ($($right:ty)*) => {$(
        impl Add<$right> for P {
            type Output = N;
            #[inline(always)]
            fn add(self, other: $right) -> N {
                N(fuse(self.0, self.1, other.v()))
            }
        }
        impl Sub<$right> for P {
            type Output = N;
            #[inline(always)]
            fn sub(self, other: $right) -> N {
                N(fuse(self.0, self.1, -other.v()))
            }
        }
    )*};
}

macro_rules! product_last {
    ($($left:ty)*) => {$(
        impl Add<P> for $left {
            type Output = N;
            #[inline(always)]
            fn add(self, other: P) -> N {
                N(fuse(other.0, other.1, self.v()))
            }
        }
        impl Sub<P> for $left {
            type Output = N;
            #[inline(always)]
            fn sub(self, other: P) -> N {
                N(fuse(-other.0, other.1, self.v()))
            }
        }
    )*};
}

plain!(N, N; N, f64; f64, N;);
products!(N, N; N, f64; f64, N; N, P; P, N; P, f64; f64, P; P, P;);
product_first!(N f64 P);
product_last!(N f64);

impl Neg for N {
    type Output = N;
    #[inline(always)]
    fn neg(self) -> N {
        N(-self.0)
    }
}
