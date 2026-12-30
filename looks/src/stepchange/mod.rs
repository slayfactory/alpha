//! TK-1125 H-606 (`kb/task/TK-1125/step-change.md`): the price step the exchange changed, the bars and the stats `longline` and
//! `assembly` read; its command left in TK-1128. Owner: «проверь не менялся ли он внутри наших монет или у тех кого отсеяли».

pub(crate) mod bars;
mod moment;
pub(crate) mod stats;
pub(crate) mod steps;
