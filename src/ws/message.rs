use serde::Deserialize;
use crate::orderbook::model::PriceLevel;

#[derive(Debug, Deserialize)]
pub struct OrderBookMessage {
    pub bids: Vec<PriceLevel>,
    pub asks: Vec<PriceLevel>,
}

impl OrderBookMessage {
    pub fn best_bid_ask(&self) -> Option<(f64, f64)> {
        let best_bid = self
            .bids
            .iter()
            .filter_map(|b| b.price())
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let best_ask = self
            .asks
            .iter()
            .filter_map(|a| a.price())
            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        match (best_bid, best_ask) {
            (Some(bid), Some(ask)) => Some((bid, ask)),
            _ => None,
        }
    }
}

