//! TK-965 «pump snowflake» (PS-1247 → PS-1251 … PS-1254): one forward pass over a Binance USDT-M event stream (L2 book,
//! trades, liquidations, OI, mark / funding), decision points with causal features, template outcomes (labels) through the
//! fill engine, and roguelike runs (`runs`). the online fits are `fit` / `gbm` (the own GBM; the LightGBM reference is `tools/pump/tk965_fit.py`).

pub mod book;
pub mod cli;
pub mod evc;
pub mod fit;
pub mod gbm;
pub mod io;
pub mod label;
pub mod pass;
pub mod rl;
pub mod runs;

#[cfg(test)]
mod tests;
