use super::{taken, Ask};

fn ask(grid: u32, t_in: i64, t_out: i64, coin: &str) -> Ask<'_> {
    Ask {
        grid,
        t_in,
        t_out,
        size: 200.0,
        coin,
        job: 202_610,
        pos: 1,
    }
}

#[test]
fn the_deposit_takes_a_lot_only_while_its_whole_size_fits_and_each_grid_has_its_own() {
    let asks = [
        ask(0, 10, 50, "C"),
        ask(0, 10, 50, "A"),
        ask(0, 10, 50, "B"),
        ask(0, 50, 60, "D"),
        ask(250, 10, 50, "C"),
    ];
    // the third of the millisecond by coin does not fit; at 50 the first two are out again
    assert_eq!(taken(&asks), [false, true, true, true, true]);
}
