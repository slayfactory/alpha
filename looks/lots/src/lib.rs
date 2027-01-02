//! TK-1125: every lot's outcome is written once into a table (`alpha-look assembly --sticks double-dump`) and a row of the doubled
//! set is replayed from it: the deposit, the brakes, the ceilings, the roads and the stresses of `looks`' `rows/sticks/double.rs`,
//! which stays the source of truth of what a row is. Owner: «можно ли то что делается ускорить кратно?».

pub mod blows;
pub mod deal;
pub mod mark;
pub mod measure;
pub mod report;
pub mod roads;
pub mod runs;
pub mod spec;
pub mod table;

#[cfg(test)]
mod tests;
