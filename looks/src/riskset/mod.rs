//! TK-1125 H-601 (`kb/task/TK-1125/risk-set.md`): the lots, the money and the take's walk of the risk set, which `assembly` reads;
//! its command left in TK-1128. Owner: «я про новое. что снизит рисковую нагрузку».

pub(crate) mod books;
pub(crate) mod lots;
pub(crate) mod money;
#[cfg(test)]
mod tests;
pub(crate) mod walk;
