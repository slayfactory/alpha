//! What each of the exchange's error codes means to the bot (the table is also on `kb/task/TK-1129/wire.md`).

/// The request that was answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Place,
    Cancel,
    Status,
    /// Logon, listen key, positions.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Post-only and it would have matched: `Said::Refused`.
    Refused,
    /// The request was not carried out: `Said::Rejected`.
    Rejected,
    /// The exchange knows no such open order (cancel): `Said::Rejected`, the core asks what became of it.
    Gone,
    /// No such order at a question: `Said::Unknown`.
    Unknown,
    /// Carried out or not is not known: no answer, the core is told to ask.
    AskIt,
    /// The account, the key or the clock is not as assumed: `Said::Rejected` and the bot stops opening.
    Stop,
}

pub fn verdict(code: i32, asked: Asked) -> Verdict {
    match code {
        // Post Only would have taken.
        -5022 => Verdict::Refused,
        // "Unknown order sent": filled, cancelled or never there.
        -2011 if asked == Asked::Cancel => Verdict::Gone,
        -2013 if asked == Asked::Status => Verdict::Unknown,
        -2013 if asked == Asked::Cancel => Verdict::Gone,
        // Unknown error; unexpected response and timeout: "execution status unknown". A duplicate id: the order is there already.
        -1000 | -1006 | -1007 | -4116 if asked != Asked::Other => Verdict::AskIt,
        // Too many requests (an IP ban follows), bad signature or key, clock out of the window, margin gone, account not in hedge mode,
        // trading of this account restricted: nothing sent next would fare better.
        -1003 | -1021 | -1022 | -2014 | -2015 | -2018 | -2019 | -4061 | -4400 => Verdict::Stop,
        // Everything else is this request's own: -1001 internal, -1008 throttled (exits are exempt), -1015 too many orders, -2010, -2020,
        // -2022 (a close over the position), -2025, -4004 and the other filters, -4131 price band, -4164 under 5 $.
        _ => Verdict::Rejected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_rows() {
        assert_eq!(verdict(-5022, Asked::Place), Verdict::Refused);
        assert_eq!(verdict(-2011, Asked::Cancel), Verdict::Gone);
        assert_eq!(verdict(-2013, Asked::Status), Verdict::Unknown);
        assert_eq!(verdict(-1007, Asked::Place), Verdict::AskIt);
        assert_eq!(verdict(-1007, Asked::Other), Verdict::Rejected);
        assert_eq!(verdict(-2019, Asked::Place), Verdict::Stop);
        assert_eq!(verdict(-4061, Asked::Place), Verdict::Stop);
        assert_eq!(verdict(-1021, Asked::Cancel), Verdict::Stop);
        for code in [-1001, -1008, -1015, -2022, -4131, -4164, -9999] {
            assert_eq!(verdict(code, Asked::Place), Verdict::Rejected, "{code}");
        }
    }
}
