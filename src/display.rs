use crate::orderbook::state::BestPrices;

pub fn print_update(prices: &BestPrices) {
    println!(
        "[UPDATE] Bid: ${:.2} | Ask: ${:.2} | Spread: ${:.2}",
        prices.bid,
        prices.ask,
        prices.spread()
    );
}
