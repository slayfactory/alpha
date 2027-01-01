use alpha_bot::sim::{NoBook, Road};
use alpha_bot::types::{Ns, E8};

use super::*;

const C: Coin = Coin(0);

/// Sends one buy at 1.0 on the first print, a market sale of what is filled when it hears of the fill, and asks for one clock.
struct OneLot {
    sent: bool,
    clock: Option<Ns>,
    heard: Vec<(Ns, Said)>,
    clocks: Vec<Ns>,
}

impl Core for OneLot {
    fn on(&mut self, ev: Timed, out: &mut Out) {
        let order = |id, kind, sig_ms| {
            Act::Send(Order {
                id: OrderId(id),
                coin: C,
                side: Side::Long,
                kind,
                px: E8,
                qty: 10 * E8,
                sig_ms,
                at_ms: sig_ms,
            })
        };
        match ev.ev {
            Event::Print(p) if !self.sent => {
                self.sent = true;
                self.clock = Some((p.t_ms + 1) * NS_IN_MS);
                out.act(order(1, Kind::Entry, p.t_ms));
            }
            Event::Answer(a) => {
                self.heard.push((ev.at, a.said));
                if matches!(a.said, Said::Filled { maker: true, .. }) {
                    out.act(order(2, Kind::Market, ev.at / NS_IN_MS));
                }
            }
            Event::Clock => {
                self.clocks.push(ev.at);
                self.clock = None;
            }
            Event::Print(_) | Event::Position { .. } => {}
        }
    }

    fn deadline(&self) -> Option<Ns> {
        self.clock
    }
}

fn print(t_ms: i64, px: i64, taker_buy: bool) -> Print {
    Print {
        coin: C,
        px,
        qty: E8,
        t_ms,
        id: 0,
        taker_buy,
    }
}

#[test]
fn a_lot_from_the_print_to_the_rows() {
    let prints = [
        print(100, E8, true),
        print(105, E8 - 1000, false),
        print(120, E8 + 1000, false),
        print(200, E8, true),
    ];
    let mut core = OneLot {
        sent: false,
        clock: None,
        heard: Vec::new(),
        clocks: Vec::new(),
    };
    let mut sim = Sim::new(Road::default(), NoBook, Vec::new());
    let meta = [Meta {
        coin: "AUSDT".to_string(),
        step: 1000,
        lot: E8,
    }];
    let rows = run(&mut core, &mut sim, 0, &meta, &prints, 0..1_000, None).unwrap();
    let got: Vec<_> = rows
        .iter()
        .map(|r| (r.kind, r.ms, r.price, r.send_ms, r.flags.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            (RowKind::Send, 100, E8, 100, ""),
            (RowKind::Fill, 105, E8, 100, ""),
            (RowKind::Exit, 120, E8 + 1000, 100, "market stoodin"),
        ]
    );
    assert_eq!(core.clocks, [101 * NS_IN_MS]);
    let at: Vec<Ns> = core.heard.iter().map(|h| h.0 / NS_IN_MS).collect();
    assert_eq!(at, [108, 109, 124]);
}
