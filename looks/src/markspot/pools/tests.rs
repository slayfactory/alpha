use super::event::{amounts, price, word, SYNC, V3};
use super::{Kind, Pool, USDT, WBNB};

fn pool(kind: Kind, token: &'static str, quote: &'static str) -> Pool {
    Pool {
        coin: "X",
        name: "test",
        id: "0x4620f5c127a6055fbebb1f71327d60ff079c9060",
        kind,
        token,
        quote,
        bnb: false,
    }
}

/// A real `Swap` of the ON / USDT pool (block 125000758): the amounts paid and received give the price it moved through.
const SWAP: &str = "0x0000000000000000000000000000000000000000000000a4cafe4424d79bf984ffffffffffffffffffffffffffffffffffffffffffffffeda962c3a8fc7538c6000000000000000000000000000000000000000055604ef4211ee925df5754e200000000000000000000000000000000000000000001581ae57d7f0674cae008ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffaa340000000000000000000000000000000000000000000000000164654dd384737b0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn the_price_of_a_swap_event_is_the_amounts_ratio() {
    let on = "0x0e4f6209ed984b21edea43ace6e09559ed051d48";
    let p = pool(Kind::V3, on, USDT);
    let id = p.id;
    let got = price(&p, id, &[V3], SWAP).unwrap_or(f64::NAN);
    // ON paid in (word 0), USDT paid out (word 1, negative)
    let paid = word(SWAP, 0).unwrap_or(f64::NAN);
    // the second amount is negative: the low half of its two's complement
    let low = SWAP.get(2 + 96..2 + 128).unwrap_or_default();
    let out = u128::from_str_radix(low, 16).map_or(f64::NAN, |v| v.wrapping_neg() as f64);
    assert!(
        (out / paid / got - 1.0).abs() < 0.005,
        "{got} {}",
        out / paid
    );
    assert!(
        (got - 0.111_28).abs() < 0.000_5,
        "the level of 1 October: {got}"
    );
    let (token, quote) = amounts(&p, SWAP).unwrap_or((f64::NAN, f64::NAN));
    assert!((token - paid).abs() < 1e6 && (quote - out).abs() < 1e6);
    // the other order of the two tokens turns the price over
    let other = pool(Kind::V3, USDT, on);
    let back = price(&other, id, &[V3], SWAP).unwrap_or(f64::NAN);
    assert!((got * back - 1.0).abs() < 1e-12);
    // another pool's event and another event are not prices of this one
    assert!(price(
        &p,
        "0x0000000000000000000000000000000000000001",
        &[V3],
        SWAP
    )
    .is_none());
    assert!(price(&p, id, &[SYNC], SWAP).is_none());
}

#[test]
fn a_v2_price_is_the_reserves_ratio() {
    let p = pool(Kind::V2, "0x82ec31d69b3c289e541b50e30681fd1acad24444", WBNB);
    let data = format!("0x{:064x}{:064x}", 4_000u64, 3u64);
    let got = price(&p, p.id, &[SYNC], &data).unwrap_or(f64::NAN);
    assert!((got - 3.0 / 4000.0).abs() < 1e-15);
}
