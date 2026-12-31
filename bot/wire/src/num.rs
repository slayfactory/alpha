//! Integers of 1e-8 to decimal text and back. No float: a number either is read exactly or not at all.

/// Where text goes: a fixed buffer or a `Vec` with room made at the start.
pub trait Sink {
    fn put(&mut self, b: &[u8]);
}

impl Sink for Vec<u8> {
    fn put(&mut self, b: &[u8]) {
        self.extend_from_slice(b);
    }
}

/// A buffer of fixed length that remembers when something did not fit.
#[derive(Clone, Copy, Debug)]
pub struct Fixed<const N: usize> {
    buf: [u8; N],
    len: usize,
    pub spilt: bool,
}

impl<const N: usize> Default for Fixed<N> {
    fn default() -> Self {
        Fixed {
            buf: [0; N],
            len: 0,
            spilt: false,
        }
    }
}

impl<const N: usize> Fixed<N> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.buf.get(..self.len).unwrap_or(&[])
    }
}

impl<const N: usize> Sink for Fixed<N> {
    fn put(&mut self, b: &[u8]) {
        match self.buf.get_mut(self.len..self.len + b.len()) {
            Some(to) => {
                to.copy_from_slice(b);
                self.len += b.len();
            }
            None => self.spilt = true,
        }
    }
}

pub fn put_int(out: &mut impl Sink, mut v: u64) {
    let mut digits = [0_u8; 20];
    let mut n = 0;
    for slot in digits.iter_mut().rev() {
        *slot = b'0' + u8::try_from(v % 10).unwrap_or(0);
        v /= 10;
        n += 1;
        if v == 0 {
            break;
        }
    }
    out.put(digits.get(digits.len() - n..).unwrap_or(&[]));
}

/// How many decimals a `tickSize` or `stepSize` of 1e-8 units has.
pub fn decimals(step: i64) -> u32 {
    let mut d = 8;
    let mut unit = 10;
    while d > 0 && step % unit == 0 {
        d -= 1;
        unit *= 10;
    }
    d
}

/// `v` (1e-8, not negative) with exactly `places` decimals. The caller has checked that nothing is lost.
pub fn put_dec(out: &mut impl Sink, v: i64, places: u32) {
    let v = u64::try_from(v).unwrap_or(0);
    put_int(out, v / 100_000_000);
    if places == 0 {
        return;
    }
    out.put(b".");
    let mut unit = 10_000_000_u64;
    let mut frac = v % 100_000_000;
    for _ in 0..places.min(8) {
        out.put(&[b'0' + u8::try_from(frac / unit).unwrap_or(0)]);
        frac %= unit;
        unit /= 10;
    }
}

/// Digits only, one at least.
pub fn parse_uint(text: &[u8]) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    text.iter().try_fold(0_u64, |v, &b| {
        let d = b.checked_sub(b'0').filter(|&d| d < 10)?;
        v.checked_mul(10)?.checked_add(u64::from(d))
    })
}

/// `[-]digits[.digits]` as 1e-8. Digits past the eighth decimal must be zero when `exact`; without it they are cut (an average price).
fn parse(text: &[u8], exact: bool) -> Option<i64> {
    let (minus, text) = match text.strip_prefix(b"-") {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let dot = text.iter().position(|&b| b == b'.');
    let (whole, frac) = match dot {
        Some(at) => (text.get(..at)?, text.get(at + 1..)?),
        None => (text, &[][..]),
    };
    if dot.is_some() && frac.is_empty() {
        return None;
    }
    let mut v = parse_uint(whole)?.checked_mul(100_000_000)?;
    let mut unit = 10_000_000_u64;
    for &b in frac {
        let d = b.checked_sub(b'0').filter(|&d| d < 10)?;
        if unit == 0 {
            if exact && d != 0 {
                return None;
            }
        } else {
            v = v.checked_add(u64::from(d) * unit)?;
            unit /= 10;
        }
    }
    let v = i64::try_from(v).ok()?;
    Some(if minus { -v } else { v })
}

/// A price, a quantity: exact or nothing.
pub fn parse_dec(text: &[u8]) -> Option<i64> {
    parse(text, true)
}

/// An average: cut to 1e-8.
pub fn parse_dec_cut(text: &[u8]) -> Option<i64> {
    parse(text, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(v: i64, step: i64) -> String {
        let mut out = Vec::new();
        put_dec(&mut out, v, decimals(step));
        String::from_utf8(out).unwrap_or_default()
    }

    #[test]
    fn printed_with_the_steps_decimals() {
        assert_eq!(text(103_479_000, 1_000), "1.03479");
        assert_eq!(text(100_000_000, 1_000), "1.00000");
        assert_eq!(text(36_450_000_000, 10_000_000), "364.5");
        assert_eq!(text(36_400_000_000, 100_000_000), "364");
        assert_eq!(text(1, 1), "0.00000001");
        assert_eq!(text(8_452_300_000_000, 1_000_000_000), "84523");
    }

    #[test]
    fn read_exactly_or_not_at_all() {
        assert_eq!(parse_dec(b"1.03479"), Some(103_479_000));
        assert_eq!(parse_dec(b"-10"), Some(-1_000_000_000));
        assert_eq!(parse_dec(b"0.000000010"), Some(1));
        assert_eq!(parse_dec(b"0.000000001"), None);
        assert_eq!(parse_dec_cut(b"0.123456789"), Some(12_345_678));
        for bad in [
            &b""[..],
            b"-",
            b".5",
            b"5.",
            b"1.2.3",
            b"1e5",
            b" 1",
            b"99999999999999999999",
            b"+1",
        ] {
            assert_eq!(parse_dec(bad), None, "{bad:?}");
        }
    }
}
