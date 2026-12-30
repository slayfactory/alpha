//! H-621 (`kb/task/TK-1125/post-only.md`): the rows of the versions of the stick strategy, of which the stick readings take the one
//! with a third off; the version tables left in TK-1128.
//! Owner: «меня интересует всегда просадка и риск ревард» · «либо не входили с лимитками там, где палка ещё летит».

use super::{Row, Take, LIVE};

pub(super) fn versions() -> [Row; 6] {
    let near = Row {
        name: "2 near limit",
        near: true,
        ..LIVE
    };
    let still = Row {
        name: "3 + still long",
        still: true,
        ..near
    };
    let set = Row {
        name: "4 + risk set, stop limit, take none",
        take: Take::Risk,
        part: 0.0,
        risk: true,
        size: true,
        stop: true,
        ..still
    };
    [
        Row {
            name: "1 base",
            ..LIVE
        },
        near,
        still,
        set,
        Row {
            name: "4 + take a third",
            part: 1.0 / 3.0,
            ..set
        },
        Row {
            name: "4 + take half",
            part: 0.5,
            ..set
        },
    ]
}

/// Version 4 with a third off, the base of the second orders' rows.
pub(super) fn third() -> Row {
    versions()[4]
}
