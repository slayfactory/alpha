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
    /// The request was not carried out, in the exchange's words: `Said::Rejected`. It kills an order only at its placing.
    Rejected,
    /// The exchange knows no such open order (cancel): `Said::Rejected` with -2011, the core asks what became of it.
    Gone,
    /// No such order at a question: `Said::Unknown`.
    Unknown,
    /// Not known: no answer about the order, `Heard::Ask`.
    AskIt,
}

/// The exchange's overload: the request was not carried out.
pub const OVERLOADED: i32 = -1008;
/// The codes after which the bot opens nothing more: key, clock, margin, or the account may not open.
pub const STOPS: &[i32] = &[
    -1002, -1022, -2014, -2015, -2017, -2018, -2019, -2023, -4061, -4087, -4088, -4192, -4400,
];
/// The codes after which entries wait: too many requests, too many orders.
pub const HOLDS: &[i32] = &[-1003, -1015];
/// The other codes by which the exchange says that this request was not carried out: a failure it names, a parameter, a filter, this
/// symbol's own restriction.
pub const FAILED: &[i32] = &[
    // -1021: it arrived later than its `recvWindow`, which is what the window is for
    -1001, -1008, -1021, -1100, -1101, -1102, -1103, -1104, -1105, -1106, -1111, -1114, -1115,
    -1116, -1117, -1121, -2010, -2020, -2021, -2022, -2025, -2027, -4003, -4005, -4013, -4016,
    -4024, -4029, -4030, -4031, -4056, -4131, -4164, -4189, -4401, -5028,
];

/// `status` = the reply's HTTP-like status. Only what is listed is final; an unlisted code is not known.
pub fn verdict(code: i32, asked: Asked, status: u64) -> Verdict {
    // 408 and a 5xx say "not known", but for the two failures the exchange names on its 503
    if status == 408 || (status >= 500 && !matches!(code, -1001 | -1008)) {
        return Verdict::AskIt;
    }
    match (code, asked) {
        (-5022, Asked::Place) => Verdict::Refused,
        // "Unknown order sent": filled, cancelled or never there.
        (-2011 | -2013, Asked::Cancel) => Verdict::Gone,
        (-2013, Asked::Status) => Verdict::Unknown,
        // a refused question says nothing of the order
        (_, Asked::Status) => Verdict::AskIt,
        _ if [STOPS, HOLDS, FAILED].iter().any(|row| row.contains(&code)) => Verdict::Rejected,
        _ => Verdict::AskIt,
    }
}
