#[derive(Debug, Clone, PartialEq)]
pub struct BestPrices {
    pub bid: f64,
    pub ask: f64,
}

impl BestPrices {
    pub fn spread(&self) -> f64 {
        self.ask - self.bid
    }
}
