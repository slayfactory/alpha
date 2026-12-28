use super::count::{deal, falls, Body, How, Lot, Money, Prints, Quote, Stop, Take};
use super::{feed, wasm};

/// A long at 1.0 with its stop 1 % under it, filled from a deep market, leaving at `net` of its size.
fn lot(t: i64, net: f64) -> Lot {
    Lot {
        grid: 0,
        coin: 0,
        sd: 1,
        t_in: t,
        t_out: t + 10,
        p_in: 1.0,
        stop_px: 0.99,
        net,
        size: 100.0,
        usd: 1e9,
        past: 1e9,
        body: Some(Box::new(Body {
            month: 2,
            ruled: true,
            listed: true,
            how4: false,
            scale: 1.0,
            others: 0.0,
            mfe: 1.0,
            mae: -1.0,
            tape: 0.0,
            exit: None,
            early: None,
            late: None,
            stop: None,
            take: None,
        })),
    }
}

fn how(lev: f64, money: Money) -> How {
    How {
        period: 0,
        lev,
        money,
        start: 500.0,
        half: 0.0,
        market: None,
    }
}

fn sizes(lots: &[Lot], how: &How) -> Vec<f64> {
    deal(lots, how, 0).taken.iter().map(|t| t.size).collect()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn the_ceiling_is_on_our_own_money() {
    let lots = [lot(0, 0.0)];
    let risked = 500.0 * 0.01 / (0.01 + 1.4e-4 + 3.5e-4);
    let at = |lev: f64, cap: f64| sizes(&lots, &how(lev, Money::Partial { cap }))[0];
    assert!(near(at(1.0, 1000.0), risked));
    assert!(near(at(3.0, 1000.0), 3.0 * risked));
    assert!(near(at(1.0, 100.0), 100.0));
    assert!(near(at(3.0, 100.0), 300.0));
}

#[test]
fn reinvest_takes_a_share_of_the_profit_and_a_loss_whole() {
    let full = |net: f64, reinvest: f64| {
        let v = deal(
            &[lot(0, net), lot(100, 0.0)],
            &how(1.0, Money::Full { reinvest }),
            0,
        );
        (v.taken[1].dep, v.taken[0].pnl)
    };
    let (dep, won) = full(0.10, 0.3);
    assert!(near(dep, 500.0 + 0.3 * won));
    let (dep, won) = full(0.10, 1.0);
    assert!(near(dep, 500.0 + won));
    let (dep, lost) = full(-0.01, 0.3);
    assert!(near(dep, 500.0 + lost));
}

#[test]
fn the_account_ends_when_the_open_loss_eats_it() {
    // 100 x 500 $ of a lot whose worst is -3 %: -1 500 $ against 500 $
    let mut deep = lot(0, -0.001);
    if let Some(b) = &mut deep.body {
        b.mae = -3.0;
    }
    deep.stop_px = 0.999_51;
    let v = deal(&[deep, lot(100, 0.5)], &how(100.0, Money::Fixed), 0);
    assert_eq!((v.dead, v.taken.len()), (Some(0), 1));
    // closed losses alone
    let v = deal(
        &[lot(0, -0.01), lot(100, 0.0)],
        &how(125.0, Money::Fixed),
        0,
    );
    assert_eq!(v.dead, Some(0));
    assert_eq!(deal(&[lot(0, 0.01)], &how(1.0, Money::Fixed), 0).dead, None);
}

#[test]
fn the_fall_is_of_the_deposit_it_fell_from() {
    let p = [(1, 0.0, 500.0), (2, 0.0, -100.0)];
    assert_eq!(falls(&p, 500.0, true), (100.0, 10.0));
    assert_eq!(falls(&p, 500.0, false), (100.0, 20.0));
}

#[test]
fn a_feed_reads_back_and_its_cut_prints_count_the_same() {
    let q = Quote {
        top: 1.01,
        depth: [1_000.0; 14],
        cap: Some(1.0),
        own: None,
        after: Some((1.02, [2_000.0; 14])),
    };
    let prints: Prints = (1..=200_u32)
        .map(|i| (i64::from(i), 0.5 + f64::from(i) * 1e-3))
        .collect();
    let mut l = lot(0, -0.01);
    l.usd = 300.0;
    if let Some(b) = &mut l.body {
        b.exit = Some(q);
        b.early = Some(q);
        b.late = Some((40, q));
        b.stop = Some(Stop {
            t: 20,
            net: -0.012,
            may: prints.clone(),
            at_once: true,
        });
        b.take = Some(Take {
            price: 1.025,
            share: None,
            quals: prints,
        });
    }
    let mut other = lot(5, 0.01);
    other.body = None;
    let lots = vec![l, other];
    let coins = vec!["AAAUSDT".to_string()];
    let back = feed::read(&feed::write(&coins, &lots, 0)).unwrap_or_default();
    assert_eq!(back.coins, coins);
    assert_eq!(back.lots[1], lots[1]);
    for share in [None, Some(0.1), Some(0.25)] {
        for lev in [1.0, 50.0] {
            let h = How {
                half: 0.5,
                market: share,
                ..how(lev, Money::Full { reinvest: 1.0 })
            };
            let (a, b) = (deal(&lots, &h, 0), deal(&back.lots, &h, 0));
            assert_eq!(a.pieces, b.pieces, "share {share:?} lev {lev}");
        }
    }
}

#[test]
fn the_limit_at_the_stop_has_the_share_of_each_print_that_the_take_has() {
    let mut l = lot(0, -0.01);
    if let Some(b) = &mut l.body {
        // coins enough for the whole order twice over
        b.stop = Some(Stop {
            t: 20,
            net: -0.02,
            may: vec![(21, 1_000.0)],
            at_once: false,
        });
    }
    let lots = [l];
    let why = |market: Option<f64>| {
        let h = How {
            market,
            ..how(1.0, Money::Fixed)
        };
        deal(&lots, &h, 0).taken[0].why
    };
    // about 490 coins to sell: all of the print fills it, a tenth of it does not
    assert_eq!((why(None), why(Some(0.1))), (1, 2));
}

#[test]
fn a_feed_of_the_version_before_is_refused_aloud() {
    let written = feed::write(&["AAAUSDT".to_string()], &[lot(0, 0.0)], 0);
    let old = written.replacen("sitefeed 3", "sitefeed 2", 1);
    assert_ne!(old, written);
    assert!(feed::read(&written).is_ok());
    assert!(feed::read(&old).is_err_and(|e| e.contains("version")));
    // what the page calls: -1, and the page says the book is not read
    let ptr = wasm::sc_alloc(old.len());
    let load = unsafe {
        std::ptr::copy_nonoverlapping(old.as_ptr(), ptr, old.len());
        wasm::sc_load(ptr, old.len())
    };
    assert_eq!(load, -1);
}

/// A lot that took at once at the engine's size: at a size priced past its stop the limit rests instead.
#[test]
fn a_size_priced_past_the_stop_rests_at_the_limit() {
    let mut l = lot(0, -0.01);
    if let Some(b) = &mut l.body {
        // a thin book under the stop: the engine's 100 $ leave at it, a large order walks far past it
        let mut depth = [1_000.0; 14];
        depth[0] = 150.0;
        b.exit = Some(Quote {
            top: 0.991,
            depth,
            cap: None,
            own: None,
            after: None,
        });
        b.stop = Some(Stop {
            t: 20,
            net: -0.011,
            may: vec![(21, 1_000_000.0)],
            at_once: true,
        });
    }
    let lots = [l];
    let taken = |lev: f64| {
        let v = deal(&lots, &how(lev, Money::Full { reinvest: 1.0 }), 0);
        (v.taken[0].why, v.taken[0].px)
    };
    assert_eq!(taken(0.2).0, 0);
    let (why, px) = taken(50.0);
    assert_eq!(why, 1);
    assert!(near(px, 0.99), "{px}");
}

/// With the later book stored and no earlier one, the unfilled part takes the worse of that book and the walk's sale.
#[test]
fn a_rest_with_one_later_book_takes_the_worse() {
    let sold = |top: f64| {
        let mut l = lot(0, -0.01);
        if let Some(b) = &mut l.body {
            let q = Quote {
                top,
                depth: [1e9; 14],
                cap: None,
                own: None,
                after: None,
            };
            b.late = Some((40, q));
            b.stop = Some(Stop {
                t: 30,
                net: -0.05,
                may: Vec::new(),
                at_once: false,
            });
        }
        deal(&[l], &how(1.0, Money::Fixed), 0).taken[0].px
    };
    // a book under the sale's price is charged; a kinder one is not
    assert!(sold(0.90) < 0.91);
    assert!(
        (sold(0.99) - (1.0 - 0.05 + 4.9e-4)).abs() < 1e-9,
        "{}",
        sold(0.99)
    );
}
