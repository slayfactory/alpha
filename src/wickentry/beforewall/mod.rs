//! TK-1125, H-537 (PS-1547): a limit before the exchange's wall. Step 0, blind: the hours found from public minute candles (`hours`), the order machine over the tape and the one-second mark stream
//! (`machine`), and the count of orders with no R and no $ (`read`, `report`). Steps 1 - 5: the stored fills walked to their exits (`exits`) and the reading (`reading`). The second page, step 0: can the order stand there (`stand`); step 1: the order held by one account (`held`, `heldread`).

pub mod exits;
pub mod held;
pub mod heldread;
pub mod hours;
pub mod machine;
pub mod read;
pub mod reading;
pub mod report;
pub mod stand;

/// The places of the order before the wall, a share of the wall; the registered one first.
pub const PLACES: [f64; 4] = [0.015, 0.005, 0.01, 0.02];
/// The walls: 0 = the true one (the coin's bound), the others = false walls, the bound less this (coins of the 15 % bound only).
pub const WALLS: [f64; 6] = [0.0, 0.06, 0.05, 0.04, 0.03, 0.02];
/// The bound of the coins the false walls are drawn on.
pub const FALSE_ON: f64 = 0.15;
/// A variant is (wall, place): `wall * PLACES.len() + place`.
pub const VARIANTS: usize = WALLS.len() * PLACES.len();

/// The bound the variant's wall is drawn with on a coin of bound `bound`; `None` = not drawn on this coin.
pub fn wall_bound(wall: usize, bound: f64) -> Option<f64> {
    let less = *WALLS.get(wall)?;
    if wall == 0 {
        return Some(bound);
    }
    ((bound - FALSE_ON).abs() < 1e-9).then_some(bound - less)
}

/// (wall, place) of a variant.
pub fn split(variant: usize) -> (usize, usize) {
    (variant / PLACES.len(), variant % PLACES.len())
}

/// The name of a wall in the tables.
pub fn wall_name(wall: usize) -> String {
    match WALLS.get(wall) {
        Some(&x) if wall > 0 => format!("false-{:.0}", x * 100.0),
        _ => "true".to_string(),
    }
}

/// The coins of a list file: commas or lines, LYNUSDT out.
pub fn symbols(path: &std::path::Path) -> anyhow::Result<Vec<String>> {
    use anyhow::Context;
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    Ok(text
        .split([',', '\n', '\r'])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .map(str::to_string)
        .collect())
}

/// `work` over every item on `threads` threads, the results in the items' order.
pub fn parallel<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut got: Vec<(usize, R)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..threads.max(1))
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(item) = items.get(k) else {
                            break;
                        };
                        mine.push((k, work(item)));
                    }
                    mine
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    got.sort_by_key(|x| x.0);
    got.into_iter().map(|x| x.1).collect()
}

#[cfg(test)]
mod tests;
