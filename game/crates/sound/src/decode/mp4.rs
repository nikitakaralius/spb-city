//! Разбор коробок m4a: где лежат куски AAC и сколько отсчётов пропустить в начале.

pub(super) struct Track<'file> {
    pub config: &'file [u8],
    pub packets: Vec<&'file [u8]>,
    /// Разгон кодека в начале записи.
    pub skip: usize,
    pub length: Option<usize>,
}

fn number(bytes: &[u8], at: usize, size: usize) -> Option<u64> {
    bytes.get(at..at + size).map(|slice| slice.iter().fold(0, |sum, byte| sum << 8 | u64::from(*byte)))
}

fn small(bytes: &[u8], at: usize) -> Option<usize> {
    number(bytes, at, 4).map(|value| value as usize)
}

fn boxes(mut bytes: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let name = bytes.get(4..8)?;
        let (head, size) = match small(bytes, 0)? {
            0 => (8, bytes.len()),
            1 => (16, number(bytes, 8, 8)? as usize),
            size => (8, size),
        };
        let body = bytes.get(head..size)?;
        bytes = &bytes[size..];
        Some((name, body))
    })
}

fn find<'file>(bytes: &'file [u8], path: &[&[u8; 4]]) -> Option<&'file [u8]> {
    path.iter().try_fold(bytes, |inside, name| boxes(inside).find(|(found, _)| found == *name).map(|(_, body)| body))
}

/// Настройка декодера из вложенных описаний `esds`.
fn config(mut bytes: &[u8]) -> Option<&[u8]> {
    const STREAM: u8 = 3;
    const DECODER: u8 = 4;
    const SPECIFIC: u8 = 5;
    loop {
        let (&tag, rest) = bytes.split_first()?;
        let digits = rest.iter().take(4).position(|byte| byte & 0x80 == 0)? + 1;
        let size = rest[..digits].iter().fold(0, |sum, byte| sum << 7 | usize::from(byte & 0x7f));
        let body = rest.get(digits..digits + size)?;
        match tag {
            STREAM => bytes = body.get(3..)?,
            DECODER => bytes = body.get(13..)?,
            SPECIFIC => return Some(body),
            _ => bytes = &rest[digits + size..],
        }
    }
}

fn packets<'file>(file: &'file [u8], table: &[u8]) -> Option<Vec<&'file [u8]>> {
    let sizes = find(table, &[b"stsz"])?;
    let (same, count) = (small(sizes, 4)?, small(sizes, 8)?);
    let runs = find(table, &[b"stsc"])?;
    let (offsets, wide) = match find(table, &[b"stco"]) {
        Some(offsets) => (offsets, 4),
        None => (find(table, &[b"co64"])?, 8),
    };
    let chunks = small(offsets, 4)?;
    let run_count = small(runs, 4)?;
    let mut packets = Vec::with_capacity(count.min(file.len()));
    let mut run = 0;
    for chunk in 0..chunks {
        while run + 1 < run_count && small(runs, 8 + 12 * (run + 1))? <= chunk + 1 {
            run += 1;
        }
        let mut at = number(offsets, 8 + wide * chunk, wide)? as usize;
        for _ in 0..small(runs, 8 + 12 * run + 4)? {
            if packets.len() == count {
                break;
            }
            let size = if same > 0 { same } else { small(sizes, 12 + 4 * packets.len())? };
            packets.push(file.get(at..at + size)?);
            at += size;
        }
    }
    Some(packets)
}

/// Сколько отсчётов занял разгон кодека и сколько в записи настоящих: программа Apple пишет это строкой шестнадцатеричных чисел.
fn edges(movie: &[u8]) -> Option<(usize, usize)> {
    const NAME: &[u8] = b"iTunSMPB";
    let tags = find(find(movie, &[b"udta", b"meta"])?.get(4..)?, &[b"ilst"])?;
    let tag = boxes(tags).map(|(_, tag)| tag).find(|tag| find(tag, &[b"name"]).is_some_and(|name| name.ends_with(NAME)))?;
    let text = std::str::from_utf8(find(tag, &[b"data"])?.get(8..)?).ok()?;
    let mut numbers = text.split_ascii_whitespace().skip(1).map(|number| usize::from_str_radix(number, 16).ok());
    let (skip, _, length) = (numbers.next()??, numbers.next()?, numbers.next()??);
    Some((skip, length))
}

pub(super) fn read(file: &[u8]) -> Option<Track<'_>> {
    let movie = find(file, &[b"moov"])?;
    let track = find(movie, &[b"trak"])?;
    let table = find(track, &[b"mdia", b"minf", b"stbl"])?;
    let entry = find(find(table, &[b"stsd"])?.get(8..)?, &[b"mp4a"])?;
    let config = config(find(entry.get(28..)?, &[b"esds"])?.get(4..)?)?;
    let (skip, length) = edges(movie).map_or((0, None), |(skip, length)| (skip, Some(length)));
    Some(Track { config, packets: packets(file, table)?, skip, length })
}
