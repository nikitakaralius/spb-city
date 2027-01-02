//! Байты сообщений. Числа здесь как в браузере: углы в `f64`, округление как у `Math.round`.

use std::f64::consts::PI;

use shared::js;

/// Сообщение обрезано, незнакомо или с лишним хвостом.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed;

pub trait Wire: Sized {
    fn write(&self, out: &mut Vec<u8>);
    fn read(input: &mut &[u8]) -> Result<Self, Malformed>;
}

fn take<'a>(input: &mut &'a [u8], length: usize) -> Result<&'a [u8], Malformed> {
    let (head, rest) = input.split_at_checked(length).ok_or(Malformed)?;
    *input = rest;
    Ok(head)
}

macro_rules! number {
    ($($type:ident),*) => {$(
        impl Wire for $type {
            fn write(&self, out: &mut Vec<u8>) {
                out.extend(self.to_le_bytes());
            }

            fn read(input: &mut &[u8]) -> Result<Self, Malformed> {
                let bytes = take(input, size_of::<$type>())?;
                Ok($type::from_le_bytes(bytes.try_into().map_err(|_| Malformed)?))
            }
        }
    )*};
}
number!(u8, u16, f32, f64);

impl Wire for bool {
    fn write(&self, out: &mut Vec<u8>) {
        out.push((*self).into());
    }

    fn read(input: &mut &[u8]) -> Result<Self, Malformed> {
        Ok(u8::read(input)? == 1)
    }
}

impl Wire for String {
    fn write(&self, out: &mut Vec<u8>) {
        let length = self.floor_char_boundary(u8::MAX.into());
        out.push(length as u8);
        out.extend(&self.as_bytes()[..length]);
    }

    fn read(input: &mut &[u8]) -> Result<Self, Malformed> {
        let length = u8::read(input)?;
        Ok(Self::from_utf8_lossy(take(input, length.into())?).into_owned())
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn write(&self, out: &mut Vec<u8>) {
        let length = self.len().min(u16::MAX.into());
        (length as u16).write(out);
        self[..length].iter().for_each(|item| item.write(out));
    }

    fn read(input: &mut &[u8]) -> Result<Self, Malformed> {
        let length = u16::read(input)?;
        (0..length).map(|_| T::read(input)).collect()
    }
}

const TURN: f64 = 2.0 * PI;
const STEPS: f64 = 65536.0;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Angle(pub f64);

impl Wire for Angle {
    fn write(&self, out: &mut Vec<u8>) {
        js::to_u16(js::round((self.0 / TURN) * STEPS)).write(out);
    }

    fn read(input: &mut &[u8]) -> Result<Self, Malformed> {
        let angle = (f64::from(u16::read(input)?) / STEPS) * TURN;
        Ok(Self(if angle > PI { angle - TURN } else { angle }))
    }
}

macro_rules! record {
    ($(#[$meta:meta])* $name:ident { $($field:ident: $type:ty),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name { $(pub $field: $type),* }

        // У сообщения без полей читать и писать нечего.
        #[allow(unused_variables)]
        impl $crate::wire::Wire for $name {
            fn write(&self, out: &mut Vec<u8>) {
                $($crate::wire::Wire::write(&self.$field, out);)*
            }

            fn read(input: &mut &[u8]) -> Result<Self, $crate::wire::Malformed> {
                Ok(Self { $($field: $crate::wire::Wire::read(input)?),* })
            }
        }
    };
}

macro_rules! choice {
    ($name:ident { $($option:ident),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($option),* }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$option),*];
        }

        impl $crate::wire::Wire for $name {
            fn write(&self, out: &mut Vec<u8>) {
                out.push(*self as u8);
            }

            fn read(input: &mut &[u8]) -> Result<Self, $crate::wire::Malformed> {
                let index = u8::read(input)?;
                Self::ALL.get(usize::from(index)).copied().ok_or($crate::wire::Malformed)
            }
        }
    };
}

macro_rules! messages {
    ($name:ident { $($code:literal => $kind:ident($body:ty)),* $(,)? }) => {
        #[derive(Debug, Clone, PartialEq)]
        pub enum $name { $($kind($body)),* }

        impl $name {
            pub fn encode(&self) -> Vec<u8> {
                let mut out = Vec::new();
                match self {
                    $(Self::$kind(body) => {
                        out.push($code);
                        $crate::wire::Wire::write(body, &mut out);
                    })*
                }
                out
            }

            pub fn decode(mut bytes: &[u8]) -> Result<Self, $crate::wire::Malformed> {
                let input = &mut bytes;
                let message = match <u8 as $crate::wire::Wire>::read(input)? {
                    $($code => Self::$kind($crate::wire::Wire::read(input)?),)*
                    _ => return Err($crate::wire::Malformed),
                };
                if input.is_empty() { Ok(message) } else { Err($crate::wire::Malformed) }
            }
        }
    };
}

pub(crate) use {choice, messages, record};
