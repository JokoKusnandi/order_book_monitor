use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PriceLevel(
    pub String, 
    pub String);

impl PriceLevel {
    pub fn price(&self) -> Option<f64> {
        self.0.parse::<f64>().ok()
    }
}
