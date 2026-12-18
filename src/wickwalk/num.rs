//! Checked numeric conversions of the wick modules: an integer to `f64` without `as` (`clippy::cast_precision_loss`) and a whole `f64` to an index without `as` (`clippy::cast_possible_truncation`).
//! Every result is the same value `as` gives (one rounding to nearest even for the integer to `f64`; the truncation toward zero, saturating, for the float to integer), so a table written through these functions is bit-for-bit the one `as` wrote.

/// `v as f64`, bit for bit: the two 32-bit halves are exact in `f64`, the product by 2^32 is exact, and the sum rounds once to nearest even, as the hardware conversion does.
#[inline]
pub fn f64_from_u64(v: u64) -> f64 {
    let hi = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

/// `v as f64` for a signed integer (the rounding is symmetric about zero).
#[inline]
pub fn f64_from_i64(v: i64) -> f64 {
    let m = f64_from_u64(v.unsigned_abs());
    if v < 0 {
        -m
    } else {
        m
    }
}

/// `v as f64` for an index or a count.
#[inline]
pub fn f64_from_usize(v: usize) -> f64 {
    f64_from_u64(u64::try_from(v).unwrap_or(u64::MAX))
}

/// The sign and the magnitude of `x` truncated toward zero, as a `u64` saturating at `u64::MAX`; NaN is `(false, 0)`. Read from the bits: the value is `m x 2^(e - 52)` with the 53-bit integer `m`.
fn trunc_parts(x: f64) -> (bool, u64) {
    let bits = x.to_bits();
    let neg = (bits >> 63) == 1;
    let frac = bits & ((1u64 << 52) - 1);
    let e = i32::try_from((bits >> 52) & 0x7FF).unwrap_or(0) - 1023;
    if e < 0 {
        return (neg, 0);
    }
    if e == 1024 && frac != 0 {
        return (false, 0);
    }
    if e >= 64 {
        return (neg, u64::MAX);
    }
    let m = frac | (1u64 << 52);
    let v = if e >= 52 {
        m << u32::try_from(e - 52).unwrap_or(0)
    } else {
        m >> u32::try_from(52 - e).unwrap_or(63)
    };
    (neg, v)
}

/// `x as i64`: toward zero, saturating at `i64::MIN` / `i64::MAX`, NaN is 0.
#[inline]
pub fn i64_from_f64(x: f64) -> i64 {
    let (neg, v) = trunc_parts(x);
    if neg {
        0i64.checked_sub_unsigned(v).unwrap_or(i64::MIN)
    } else {
        i64::try_from(v).unwrap_or(i64::MAX)
    }
}

/// `x as usize`: toward zero, a negative value and NaN are 0, saturating at `usize::MAX`.
#[inline]
pub fn usize_from_f64(x: f64) -> usize {
    let (neg, v) = trunc_parts(x);
    if neg {
        0
    } else {
        usize::try_from(v).unwrap_or(usize::MAX)
    }
}

/// `x as u32`: toward zero, a negative value and NaN are 0, saturating at `u32::MAX`.
#[inline]
pub fn u32_from_f64(x: f64) -> u32 {
    u32::try_from(usize_from_f64(x)).unwrap_or(u32::MAX)
}

/// `x as f32`, bit for bit (IEEE round to nearest even, subnormals, overflow to infinity); NaN stays a NaN. Done on the bits: the 53-bit significand is shifted down to 24 bits (fewer in the subnormal range) with the rounding of the dropped part.
pub fn f32_from_f64(x: f64) -> f32 {
    let bits = x.to_bits();
    let sign: u32 = if bits >> 63 == 1 { 0x8000_0000 } else { 0 };
    let exp = (bits >> 52) & 0x7FF;
    let frac = bits & ((1u64 << 52) - 1);
    if exp == 0x7FF {
        return f32::from_bits(sign | 0x7F80_0000 | if frac != 0 { 0x0040_0000 } else { 0 });
    }
    if exp == 0 {
        return f32::from_bits(sign); // below 2^-1022: far under the smallest f32 subnormal
    }
    let e = i64::try_from(exp).unwrap_or(0) - 1023;
    if e > 127 {
        return f32::from_bits(sign | 0x7F80_0000);
    }
    let m = frac | (1u64 << 52); // the value is m x 2^(e - 52)
    let shift: u32 = if e >= -126 {
        29
    } else {
        29 + u32::try_from(-126 - e).unwrap_or(64)
    };
    if shift > 54 {
        return f32::from_bits(sign); // under half of the smallest subnormal
    }
    let mut q = m >> shift;
    let rem = m & ((1u64 << shift) - 1);
    let half = 1u64 << (shift - 1);
    if rem > half || (rem == half && q & 1 == 1) {
        q += 1;
    }
    let body: u32 = if e >= -126 {
        // a carry out of the 24-bit significand (q = 2^24) adds one to the exponent field, and the top exponent is the infinity
        (u32::try_from(e + 127).unwrap_or(0) << 23) + u32::try_from(q - (1u64 << 23)).unwrap_or(0)
    } else {
        u32::try_from(q).unwrap_or(0) // a subnormal; q = 2^23 is the smallest normal, whose encoding it already is
    };
    f32::from_bits(sign | body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_to_f64_is_the_as_cast() {
        let probes: [u64; 14] = [
            0,
            1,
            2,
            (1 << 53) - 1,
            1 << 53,
            (1 << 53) + 1,
            (1 << 53) + 2,
            (1 << 53) + 3,
            u64::MAX,
            u64::MAX - 1,
            u64::MAX - 1023,
            0x8000_0000_0000_0400,
            0x8000_0000_0000_0401,
            1_734_480_000_123,
        ];
        for &v in &probes {
            assert_eq!(f64_from_u64(v).to_bits(), (v as f64).to_bits(), "{v}");
            if let Ok(s) = i64::try_from(v) {
                assert_eq!(f64_from_i64(s).to_bits(), (s as f64).to_bits(), "{s}");
                assert_eq!(f64_from_i64(-s).to_bits(), ((-s) as f64).to_bits(), "-{s}");
            }
        }
        assert_eq!(
            f64_from_i64(i64::MIN).to_bits(),
            (i64::MIN as f64).to_bits()
        );
        assert_eq!(
            f64_from_usize(123_456_789).to_bits(),
            123_456_789f64.to_bits()
        );
    }

    #[test]
    fn float_to_int_is_the_as_cast() {
        let two63 = 9_223_372_036_854_775_808_u64 as f64;
        let two64 = two63 * 2.0;
        let probes = [
            0.0,
            -0.0,
            0.4,
            1.0,
            -1.0,
            -0.9,
            1.5,
            -1.5,
            2.999_999_9,
            1e9,
            -1e9,
            1_734_480_000.123,
            4_503_599_627_370_495.5,
            9_007_199_254_740_993.0,
            1e15,
            1e18,
            two63,
            -two63,
            two63 - 1024.0,
            -two63 - 2048.0,
            two64,
            two64 - 2048.0,
            0.5 * two63,
            1e19,
            -1e19,
            f64::MAX,
            f64::MIN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::MIN_POSITIVE,
            4_294_967_295.9,
            4_294_967_296.0,
        ];
        for &x in &probes {
            assert_eq!(i64_from_f64(x), x as i64, "i64 {x}");
            assert_eq!(usize_from_f64(x), x as usize, "usize {x}");
            assert_eq!(u32_from_f64(x), x as u32, "u32 {x}");
        }
    }

    #[test]
    fn f64_to_f32_is_the_as_cast() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut probes: Vec<f64> = vec![
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.1,
            1.0e-45,
            1.4e-45,
            7.0e-46,
            f64::from(f32::MAX),
            f64::from(f32::MAX) * (1.0 + 1e-8),
            f64::from(f32::MAX) * (1.0 + 4e-8),
            f64::from(f32::MIN_POSITIVE),
            f64::from(f32::MIN_POSITIVE) * 0.999_999_9,
            1e300,
            -1e300,
            1e-300,
            f64::MIN_POSITIVE,
            f64::INFINITY,
            f64::NEG_INFINITY,
            16_777_217.0,
            16_777_219.0,
            0.000_123_456_789,
            2.5e-7,
        ];
        for _ in 0..400_000 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            probes.push(f64::from_bits(state));
            // values around the f32 range, where the rounding and the subnormals live
            let mant = (state >> 12) | 0x3FF0_0000_0000_0000;
            let e = i32::try_from(state % 330).unwrap_or(0) - 160;
            probes.push(
                f64::from_bits(mant & 0x000F_FFFF_FFFF_FFFF | 0x3FF0_0000_0000_0000) * 2f64.powi(e),
            );
        }
        for &x in &probes {
            let (a, b) = (f32_from_f64(x), x as f32);
            assert!(
                a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                "{x:e}: {:#x} vs {:#x}",
                a.to_bits(),
                b.to_bits()
            );
        }
    }
}
