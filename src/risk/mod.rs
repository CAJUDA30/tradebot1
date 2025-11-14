// Risk management system
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskParameters {
    pub position_size: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub max_leverage: u32,
}

pub mod controller;
pub mod position_sizing;
pub mod stop_loss;

