//! Возит числа в видеокарту. `Queue::write_buffer` на каждую запись заводит и выбрасывает свой буфер, а это
//! обращение к системе: из-за него кадр то и дело вставал. Здесь ящики одни и те же и ходят по кругу.

pub use chests::Carrier;

#[cfg(not(target_arch = "wasm32"))]
mod chests {
    use std::sync::mpsc::{Receiver, Sender, channel};
    use wgpu::{Buffer, *};

    const CHEST: u64 = 1 << 20;
    /// Столько пустых ящиков ждут следующих кадров, и столько же полных уезжают одной отправкой.
    const SPARE: usize = 8;

    /// Открытый ящик и сколько байт в нём занято.
    struct Open {
        chest: Buffer,
        used: u64,
    }

    pub struct Carrier {
        open: Option<Open>,
        full: Vec<Buffer>,
        spare: Vec<Buffer>,
        back: (Sender<Buffer>, Receiver<Buffer>),
        copies: Option<CommandEncoder>,
    }

    impl Carrier {
        pub fn new() -> Self {
            Self { open: None, full: Vec::new(), spare: Vec::new(), back: channel(), copies: None }
        }

        fn take_chest(&mut self, device: &Device) -> Buffer {
            self.spare.extend(self.back.1.try_iter());
            let spare = self.spare.pop();
            self.spare.truncate(SPARE);
            spare.unwrap_or_else(|| {
                let usage = BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC;
                device.create_buffer(&BufferDescriptor { label: Some("carrier"), size: CHEST, usage, mapped_at_creation: true })
            })
        }

        /// Кладёт байты в ящик; в буфере они окажутся перед следующей отправкой. Место и длина кратны четырём.
        pub fn write(&mut self, device: &Device, queue: &Queue, to: &Buffer, mut offset: u64, mut data: &[u8]) {
            while !data.is_empty() {
                let mut open = self.open.take().unwrap_or_else(|| Open { chest: self.take_chest(device), used: 0 });
                let (part, rest) = data.split_at(data.len().min((CHEST - open.used) as usize));
                let size = part.len() as u64;
                let place = open.used..open.used + size;
                open.chest.get_mapped_range_mut(place).expect("ящик открыт").copy_from_slice(part);
                let create = || device.create_command_encoder(&CommandEncoderDescriptor::default());
                self.copies.get_or_insert_with(create).copy_buffer_to_buffer(&open.chest, open.used, to, offset, size);
                open.used = (open.used + size).next_multiple_of(MAP_ALIGNMENT);
                if open.used < CHEST {
                    self.open = Some(open);
                } else {
                    self.full.push(open.chest);
                }
                (data, offset) = (rest, offset + size);
                if self.full.len() == SPARE {
                    self.send(queue, None);
                }
            }
        }

        /// Отправляет всё сложенное, а за ним команды кадра.
        pub fn send(&mut self, queue: &Queue, frame: Option<CommandBuffer>) {
            self.full.extend(self.open.take().map(|open| open.chest));
            self.full.iter().for_each(Buffer::unmap);
            queue.submit(self.copies.take().map(CommandEncoder::finish).into_iter().chain(frame));
            for sent in self.full.drain(..) {
                let (back, returned) = (self.back.0.clone(), sent.clone());
                sent.map_async(MapMode::Write, .., move |result| {
                    if result.is_ok() {
                        // возить уже может быть некому: игру закрыли
                        let _ = back.send(returned);
                    }
                });
            }
        }
    }
}

/// Браузер копирует числа в свою память сам, лишний ящик между ними только мешал бы.
#[cfg(target_arch = "wasm32")]
mod chests {
    use wgpu::{Buffer, *};

    pub struct Carrier;

    impl Carrier {
        pub fn new() -> Self {
            Self
        }

        pub fn write(&mut self, _: &Device, queue: &Queue, to: &Buffer, offset: u64, data: &[u8]) {
            queue.write_buffer(to, offset, data);
        }

        pub fn send(&mut self, queue: &Queue, frame: Option<CommandBuffer>) {
            queue.submit(frame);
        }
    }
}
