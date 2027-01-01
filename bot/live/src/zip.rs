//! A zip of one file, as the exchange's daily archive gives them.

use std::io;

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

/// The bytes of the first file of the archive.
pub fn first_file(z: &[u8]) -> io::Result<Vec<u8>> {
    let end = z
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .ok_or_else(|| bad("no directory"))?;
    let entry = u32_at(z, end + 16)?;
    if z.get(entry..entry + 4) != Some(b"PK\x01\x02") {
        return Err(bad("no entry"));
    }
    let method = u16_at(z, entry + 10)?;
    let (packed, size) = (u32_at(z, entry + 20)?, u32_at(z, entry + 24)?);
    let local = u32_at(z, entry + 42)?;
    let data = local + 30 + u16_at(z, local + 26)? + u16_at(z, local + 28)?;
    let body = z.get(data..data + packed).ok_or_else(|| bad("cut"))?;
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
