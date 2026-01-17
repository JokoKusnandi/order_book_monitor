## Run
cargo clean
cargo run

## Description
CLI ini memonitor Polymarket CLOB via WebSocket, menampilkan Best Bid,
Best Ask, dan Spread secara real-time.

## Assumptions
- Harga diparse sebagai f64 (cukup untuk monitoring, bukan trading)
- Order book dianggap valid jika bids & asks tersedia
