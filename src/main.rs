mod engine;
mod discovery;
mod connection;
mod ui;

use engine::AppEvent;
use std::net::SocketAddr;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (tx, mut rx) = mpsc::channel::<AppEvent>(100);
    let (ui_msg_tx, ui_msg_rx) = mpsc::channel::<String>(100);
    let (to_ui_tx, to_ui_rx) = mpsc::channel::<String>(100);
    
    // New pipeline link between engine mapping and connection dialer
    let (dial_tx, dial_rx) = mpsc::channel::<SocketAddr>(100);

    // Launch UDP Discovery background radar
    let discovery_tx = tx.clone();
    tokio::spawn(async move {
        discovery::start(discovery_tx).await;
    });

    // Launch TCP Connection background engine
    let connection_tx = tx.clone();
    tokio::spawn(async move {
        connection::start(connection_tx, ui_msg_rx, dial_rx).await;
    });

    // Background Central Processor Task
    let to_ui_tx_clone = to_ui_tx.clone();
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            match event {
                AppEvent::UserSentMessage(msg) => {
                    let _ = to_ui_tx_clone.send(format!("You: {}", msg)).await;
                    let _ = ui_msg_tx.send(msg).await;
                }
                AppEvent::NetworkMessageReceived { from: _, text } => {
                    let _ = to_ui_tx_clone.send(format!("[Friend]: {}", text)).await;
                }
                AppEvent::JoinRoom(addr) => {
                    // Forward the parsed IP straight to the connector dialer loop
                    let _ = dial_tx.send(addr).await;
                }
                AppEvent::ErrorOccurred(system_status_msg) => {
                    // Send error or connection status updates straight to your chat screen log panel
                    let _ = to_ui_tx_clone.send(system_status_msg).await;
                }
                AppEvent::LeaveRoom => {
                    break;
                }
                _ => {}
            }
        }
    });

    // Run the interactive UI dashboard on the main thread
    let ui_tx = tx.clone();
    let _ = ui::run(ui_tx, to_ui_rx);

    Ok(())
}