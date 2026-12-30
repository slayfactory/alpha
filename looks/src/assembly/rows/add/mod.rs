//! H-641 (`kb/task/TK-1125/double-add.md`): add to a stick lot that already pays, on version 4's stored lots.
//! Owner: «выясни как удвоить прибыль без просадки или с малой просадкой».

mod count;
mod deal;
mod plan;
mod table;
mod tape;

pub(in super::super) use count::write as write_count;
pub(in super::super) use table::write as write_rows;
