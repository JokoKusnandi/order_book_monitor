use futures_util::SinkExt;
use serde_json::json;
use tokio::net::TcpStream;

use tokio_tungstenite::{connect_async, WebSocketStream};
use tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

use crate::{config::*, error::AppError};


// let req = config::WS_URL.into_client_request()?;
// let (ws_stream, _) = connect_async(req).await?;


pub async fn connect_and_subscribe(
) -> Result<WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>, AppError> {
    println!("Connecting to WS: {}", WS_URL);
    // ✅ trait IntoClientRequest sekarang valid
    let mut request = WS_URL.into_client_request()?;

    // 🔥 header WAJIB untuk Cloudflare
    request
        .headers_mut()
        .insert("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)".parse().unwrap(),);
    request
        .headers_mut()
        .insert("Origin", "https://polymarket.com".parse().unwrap());

    // ✅ tipe eksplisit, inference beres
    let (mut ws, _response) =
        connect_async(request).await?;

    let subscribe_msg = json!({
        "type": "subscribe",
        "id": 1,
        "topic": "book",
        "market": MARKET_ID
    });
    // let subscribe_msg = json!({
    //     "type": "market",
    //     "assets_ids": [MARKET_ID]
    // });


    ws.send(Message::Text(subscribe_msg.to_string())).await?;
    Ok(ws)
}
