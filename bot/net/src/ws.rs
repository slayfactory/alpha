//! The client's side of WebSocket, as much as the exchange uses: whole text messages from the server, ping, pong, close.

pub const TEXT: u8 = 1;
pub const CLOSE: u8 = 8;
pub const PING: u8 = 9;
pub const PONG: u8 = 10;

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub opcode: u8,
    pub fin: bool,
    /// Where the payload lies in the bytes given, and how long the whole frame is.
    pub start: usize,
    pub end: usize,
}

/// The first frame of `b`; `None` = not all of it is here yet. A masked frame (a server must not send one) has opcode 0xFF.
pub fn next(b: &[u8]) -> Option<Frame> {
    let (&a, &l) = (b.first()?, b.get(1)?);
    let mut start = 2;
    let len = match l & 0x7f {
        126 => {
            start = 4;
            u64::from(u16::from_be_bytes([*b.get(2)?, *b.get(3)?]))
        }
        127 => {
            start = 10;
            let mut x = [0u8; 8];
            x.copy_from_slice(b.get(2..10)?);
            u64::from_be_bytes(x)
        }
        n => u64::from(n),
    };
    let opcode = if l & 0x80 != 0 { 0xff } else { a & 0x0f };
    let end = start + usize::try_from(len).ok()?.min(1 << 30);
    (end <= b.len()).then_some(Frame {
        opcode,
        fin: a & 0x80 != 0,
        start,
        end,
    })
}

/// A masked client frame of `payload` into `out`; the bytes used, or `None` if it does not fit.
pub fn client(out: &mut [u8], opcode: u8, payload: &[u8], mask: u32) -> Option<usize> {
    let n = payload.len();
    let head = if n < 126 {
        2
    } else if n <= 0xffff {
        4
    } else {
        10
    };
    let total = head + 4 + n;
    let out = out.get_mut(..total)?;
    let (h, rest) = out.split_at_mut(head);
    let (k, body) = rest.split_at_mut(4);
    h.first_mut().map(|x| *x = 0x80 | opcode)?;
    match head {
        2 => *h.get_mut(1)? = 0x80 | n as u8,
        4 => {
            *h.get_mut(1)? = 0x80 | 126;
            h.get_mut(2..4)?.copy_from_slice(&(n as u16).to_be_bytes());
        }
        _ => {
            *h.get_mut(1)? = 0x80 | 127;
            h.get_mut(2..10)?.copy_from_slice(&(n as u64).to_be_bytes());
        }
    }
    let key = mask.to_le_bytes();
    k.copy_from_slice(&key);
    // eight bytes at a time: the key twice over is the same mask
    let wide = u64::from(mask) * 0x0000_0001_0000_0001;
    let (to, to_rest) = body.as_chunks_mut::<8>();
    let (from, from_rest) = payload.as_chunks::<8>();
    for (o, p) in to.iter_mut().zip(from) {
        *o = (u64::from_le_bytes(*p) ^ wide).to_le_bytes();
    }
    for ((o, p), m) in to_rest.iter_mut().zip(from_rest).zip(key.iter().cycle()) {
        *o = p ^ m;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_frame_whole_and_cut() {
        let mut b = vec![0x81, 126, 0, 200];
        b.extend([b'a'; 200]);
        assert_eq!(
            next(&b),
            Some(Frame {
                opcode: TEXT,
                fin: true,
                start: 4,
                end: 204
            })
        );
        assert_eq!(next(&b[..203]), None);
        assert_eq!(next(&b[..1]), None);
    }

    #[test]
    fn a_client_frame_is_masked() {
        let mut out = [0u8; 64];
        let n = client(&mut out, PONG, b"abcdef", 0x0403_0201).unwrap();
        assert_eq!(&out[..6], &[0x8a, 0x86, 1, 2, 3, 4]);
        let plain: Vec<u8> = out[6..n]
            .iter()
            .zip([1u8, 2, 3, 4].iter().cycle())
            .map(|(a, k)| a ^ k)
            .collect();
        assert_eq!(plain, b"abcdef");
        assert_eq!(client(&mut out[..4], TEXT, b"abcdef", 1), None);
    }

    #[test]
    fn a_client_frame_of_every_length_is_masked_byte_by_byte() {
        let text: Vec<u8> = (0..=255).collect();
        let mut out = [0u8; 300];
        for n in 0..40 {
            let end = client(&mut out, TEXT, &text[..n], 0x8877_6655).unwrap();
            let got: Vec<u8> = out[end - n..end]
                .iter()
                .zip([0x55_u8, 0x66, 0x77, 0x88].iter().cycle())
                .map(|(a, k)| a ^ k)
                .collect();
            assert_eq!(got, &text[..n], "{n} bytes");
        }
    }
}
