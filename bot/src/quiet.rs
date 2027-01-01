//! The living list of coins left out of the pool (В-409): one small file, counted each day by `bot/replay quiet`, read by the
//! live program and its comparison. One head line and the names, a line each:
//!
//! `quiet day=YYYY-MM-DD <how it was counted> names=N sum=HEX` (tabs between the words), `day` = the last day counted.
//! `sum` = FNV-1a 64 of the whole text without the ` sum=HEX` word.

use std::collections::BTreeSet;

/// A list longer than this is not taken: the rule has gone wrong.
pub const MOST: usize = 80;
/// A list whose last counted day is more days than this behind the day under way is not taken.
pub const STALE_DAYS: i64 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// The last day counted, days since 1970-01-01.
    pub day: i64,
    pub names: BTreeSet<String>,
}

/// Why a file is not a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    /// No head line, or a word of it that cannot be read.
    Head,
    /// The text is not the one the sum was made of.
    Sum,
    /// The head says another count of names, or a name is empty, doubled or holds a space.
    Names,
    /// More than [`MOST`] names.
    Many,
    /// Counted too long ago, or on a day that has not come.
    Old,
}

fn fnv1a(parts: &[&str]) -> u64 {
    let bytes = parts.iter().flat_map(|p| p.bytes());
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

/// The day of `YYYY-MM-DD`, days since 1970-01-01.
pub fn day_of(date: &str) -> Option<i64> {
    let mut it = date.splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // the calendar counted from March, so that February ends a year
    let y = if m <= 2 { y - 1 } else { y };
    let of_era = y.rem_euclid(400);
    let of_year = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    Some(y.div_euclid(400) * 146_097 + days - 719_468)
}

/// The file's text. `how` = the words of the head between the day and the count of names.
pub fn write(date: &str, how: &str, names: &BTreeSet<String>) -> String {
    let head = format!("quiet\tday={date}\t{how}\tnames={}", names.len());
    let body: String = names.iter().map(|n| format!("{n}\n")).collect();
    let sum = fnv1a(&[&head, "\n", &body]);
    format!("{head}\tsum={sum:016x}\n{body}")
}

/// The list of a file's text; `today` = the day under way, days since 1970-01-01, where its age is judged.
pub fn read(text: &str, today: Option<i64>) -> Result<List, Bad> {
    let (head, body) = text.split_once('\n').ok_or(Bad::Head)?;
    let (head, sum) = head.rsplit_once("\tsum=").ok_or(Bad::Head)?;
    let sum = u64::from_str_radix(sum, 16).map_err(|_| Bad::Head)?;
    if fnv1a(&[head, "\n", body]) != sum {
        return Err(Bad::Sum);
    }
    let mut words = head.split('\t');
    if words.next() != Some("quiet") {
        return Err(Bad::Head);
    }
    let (mut day, mut said) = (None, None);
    for word in words {
        match word.split_once('=') {
            Some(("day", v)) => day = day_of(v),
            Some(("names", v)) => said = v.parse::<usize>().ok(),
            _ => {}
        }
    }
    let (day, said) = (day.ok_or(Bad::Head)?, said.ok_or(Bad::Head)?);
    if said > MOST {
        return Err(Bad::Many);
    }
    let mut names = BTreeSet::new();
    for name in body.lines() {
        if name.is_empty() || name.contains(char::is_whitespace) || !names.insert(name.to_string())
        {
            return Err(Bad::Names);
        }
    }
    if names.len() != said {
        return Err(Bad::Names);
    }
    if today.is_some_and(|today| !(0..=STALE_DAYS).contains(&(today - day))) {
        return Err(Bad::Old);
    }
    Ok(List { day, names })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(of: &[&str]) -> BTreeSet<String> {
        of.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn the_calendar() {
        assert_eq!(day_of("1970-01-01"), Some(0));
        assert_eq!(day_of("2000-03-01"), Some(11_017));
        assert_eq!(day_of("2026-12-31"), Some(20_818));
        assert_eq!(day_of("2027-01-01"), Some(20_819));
        assert_eq!(day_of("2026-13-01"), None);
        assert_eq!(day_of("yesterday"), None);
    }

    #[test]
    fn a_written_list_is_read_back() {
        let n = names(&["BTCUSDT", "币安人生USDT"]);
        let text = write("2026-12-31", "window_days=330", &n);
        let day = day_of("2026-12-31").unwrap();
        assert_eq!(
            read(&text, None),
            Ok(List {
                day,
                names: n.clone()
            })
        );
        assert!(read(&text, Some(day)).is_ok());
        assert!(read(&text, Some(day + STALE_DAYS)).is_ok());
        assert_eq!(read(&text, Some(day + STALE_DAYS + 1)), Err(Bad::Old));
        assert_eq!(read(&text, Some(day - 1)), Err(Bad::Old));
    }

    #[test]
    fn what_is_not_a_list() {
        let text = write("2026-12-31", "x=1", &names(&["BTCUSDT", "ETHUSDT"]));
        assert_eq!(read("", None), Err(Bad::Head));
        assert_eq!(read("BTCUSDT\n", None), Err(Bad::Head));
        // cut short, as a copy under way is
        assert_eq!(read(&text[..text.len() - 3], None), Err(Bad::Sum));
        assert_eq!(read(&text.replace("ETH", "SOL"), None), Err(Bad::Sum));
        assert_eq!(read(&text.replace("12-31", "12-30"), None), Err(Bad::Sum));
        let many: Vec<String> = (0..=MOST).map(|i| format!("C{i}USDT")).collect();
        let many = many.into_iter().collect();
        assert_eq!(
            read(&write("2026-12-31", "x=1", &many), None),
            Err(Bad::Many)
        );
    }
}
