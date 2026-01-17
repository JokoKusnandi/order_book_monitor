// fn main() {
//     println!("Hello, world!");
// }

mod config;
mod error;
mod ws;
mod orderbook;
mod display;

use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::Message;
use serde_json::Value;


use ws::message::OrderBookMessage;


#[tokio::main]
async fn main() {
    loop {
        match ws::client::connect_and_subscribe().await {
            Ok(mut socket) => {
                println!("✅ Connected & subscribed");

                while let Some(msg) = socket.next().await {
                    let msg = match msg {
                        Ok(Message::Text(text)) => text,
                        Ok(_) => continue,
                        Err(e) => {
                            eprintln!("WebSocket receive error: {}", e);
                            break;
                        }
                    };

                    // DEBUG RAW MESSAGE
                    println!("RAW: {}", msg);

                    // 1️⃣ Parse ke serde_json::Value dulu
                    let v: Value = match serde_json::from_str(&msg) {
                        Ok(v) => v,
                        Err(_) => continue,
                    };

                    // 2️⃣ Ambil "data" (Polymarket envelope)
                    let data = match v.get("data") {
                        Some(d) => d,
                        None => continue, // skip heartbeat / subscribed / etc
                    };

                    // 3️⃣ Parse data → OrderBookMessage
                    let orderbook: OrderBookMessage = match serde_json::from_value(data.clone()) {
                        Ok(o) => o,
                        Err(_) => continue,
                    };

                    // 4️⃣ Business logic
                    if let Some((bid, ask)) = orderbook.best_bid_ask() {
                        println!(
                            "📈 BID: {:.4} | 📉 ASK: {:.4} | SPREAD: {:.4}",
                            bid,
                            ask,
                            ask - bid
                        );
                    }

                    
                }
            }
            Err(e) => {
                eprintln!("WebSocket error: {}", e);
                tokio::time::sleep(
                    std::time::Duration::from_secs(5)
                ).await;
            }
        }
    }
}
