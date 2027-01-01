//! A zip of one file, as the exchange's daily archive gives them.

use std::io::{self, Read};

/// The text unpacked at a time: a day of a large coin is over a gigabyte, and the machine has less.
const BLOCK: usize = 64 * 1024;

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("zip: {what}"))
}

fn u16_at(b: &[u8], at: usize) -> io::Result<usize> {
    let s = b.get(at..at + 2).ok_or_else(|| bad("cut"))?;
    Ok(usize::from(u16::from_le_bytes([s[0], s[1]])))
}

fn u32_at(b: &[u8], at: usize) -> io::Result<usize> {
    Ok(u16_at(b, at)? | (u16_at(b, at + 2)? << 16))
}

/// The first file as the archive's directory names it.
struct Entry<'a> {
    method: usize,
    body: &'a [u8],
    size: usize,
    sum: usize,
}

fn entry(z: &[u8]) -> io::Result<Entry<'_>> {
    let end = z
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .ok_or_else(|| bad("no directory"))?;
    let entry = u32_at(z, end + 16)?;
    if z.get(entry..entry + 4) != Some(b"PK\x01\x02") {
        return Err(bad("no entry"));
    }
    let method = u16_at(z, entry + 10)?;
    let sum = u32_at(z, entry + 16)?;
    let (packed, size) = (u32_at(z, entry + 20)?, u32_at(z, entry + 24)?);
    let local = u32_at(z, entry + 42)?;
    let data = local + 30 + u16_at(z, local + 26)? + u16_at(z, local + 28)?;
    let body = z.get(data..data + packed).ok_or_else(|| bad("cut"))?;
    Ok(Entry {
        method,
        body,
        size,
        sum,
    })
}

/// The first file's lines, one by one, with only the packed archive and one block of the text held. The length and the sum are
/// known at the end alone: after an error the lines already given count for nothing.
pub fn lines(z: &[u8], line: impl FnMut(&[u8])) -> io::Result<()> {
    let e = entry(z)?;
    match e.method {
        0 => split(e.body, &e, line),
        8 => split(flate2::read::DeflateDecoder::new(e.body), &e, line),
        _ => Err(bad("method")),
    }
}

fn split(mut text: impl Read, e: &Entry<'_>, mut line: impl FnMut(&[u8])) -> io::Result<()> {
    let mut block = vec![0; BLOCK];
    let mut crc = flate2::Crc::new();
    // `kept`: the start of a line whose end is not unpacked yet.
    let (mut kept, mut size) = (0, 0);
    loop {
        let n = text.read(&mut block[kept..])?;
        if n == 0 {
            break;
        }
        let full = kept + n;
        crc.update(&block[kept..full]);
        size += n;
        let mut from = 0;
        while let Some(at) = block[from..full].iter().position(|&b| b == b'\n') {
            line(&block[from..from + at]);
            from += at + 1;
        }
        block.copy_within(from..full, 0);
        kept = full - from;
        if kept == BLOCK {
            return Err(bad("a line too long"));
        }
    }
    if size != e.size {
        return Err(bad("length"));
    }
    if usize::try_from(crc.sum()).ok() != Some(e.sum) {
        return Err(bad("sum"));
    }
    if kept > 0 {
        line(&block[..kept]);
    }
    Ok(())
}

/// The bytes of the first file of the archive, all at once: for a command a person types, never for the running program.
pub fn first_file(z: &[u8]) -> io::Result<Vec<u8>> {
    let Entry {
        method, body, size, ..
    } = entry(z)?;
    match method {
        0 => Ok(body.to_vec()),
        8 => {
            let mut out = vec![0; size];
            let n = libdeflater::Decompressor::new()
                .deflate_decompress(body, &mut out)
                .map_err(|_| bad("deflate"))?;
            if n != size {
                return Err(bad("length"));
            }
            Ok(out)
        }
        _ => Err(bad("method")),
    }
}
