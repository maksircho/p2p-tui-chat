use crate::engine::AppEvent;
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc::{Sender, Receiver};

pub async fn start(
    tx: Sender<AppEvent>, 
    mut ui_msg_rx: Receiver<String>,
    mut dial_rx: Receiver<SocketAddr>
) {
    let listener = match TcpListener::bind("0.0.0.0:9000").await {
        Ok(l) => l,
        Err(e) => {
            let _ = tx.send(AppEvent::ErrorOccurred(format!("TCP Bind Error: {}", e))).await;
            return;
        }
    };

    let mut active_stream: Option<TcpStream> = None;
    let mut buffer = [0u8; 1024];

    loop {
        tokio::select! {
            // A: Listen for incoming connections from the outside world
            Ok((stream, addr)) = listener.accept(), if active_stream.is_none() => {
                let _ = tx.send(AppEvent::ErrorOccurred(format!("✨ Peer connected from: {}", addr))).await;
                active_stream = Some(stream);
            }

            // B: Handle a command to manually dial out to a foreign IP (e.g., Germany)
            Some(target_addr) = dial_rx.recv(), if active_stream.is_none() => {
                let _ = tx.send(AppEvent::ErrorOccurred(format!("📡 Dialing global peer at {}...", target_addr))).await;
                match TcpStream::connect(target_addr).await {
                    Ok(stream) => {
                        let _ = tx.send(AppEvent::ErrorOccurred("🔒 Connected successfully!".to_string())).await;
                        active_stream = Some(stream);
                    }
                    Err(e) => {
                        let _ = tx.send(AppEvent::ErrorOccurred(format!("❌ Connection failed: {}", e))).await;
                    }
                }
            }

            // C: Read incoming data. Inline async block allows tokio::select! to handle pinning natively.
            res = async {
                if let Some(ref mut stream) = active_stream {
                    stream.read(&mut buffer).await
                } else {
                    // Type-hinted pending future keeps this branch asleep if there is no connection
                    std::future::pending::<std::io::Result<usize>>().await
                }
            } => {
                match res {
                    Ok(0) => {
                        // FIXED: Removed the extra trailing parenthesis here
                        let _ = tx.send(AppEvent::ErrorOccurred("🔌 Peer disconnected.".to_string())).await;
                        active_stream = None;
                    }
                    Ok(n) => {
                        let received_text = String::from_utf8_lossy(&buffer[..n]).to_string();
                        let fallback_addr = "127.0.0.1:9000".parse::<SocketAddr>().unwrap();
                        
                        let _ = tx.send(AppEvent::NetworkMessageReceived {
                            from: fallback_addr,
                            text: received_text,
                        }).await;
                    }
                    Err(_) => {
                        active_stream = None;
                    }
                }
            }

            // D: Listen for messages typed by YOU in the UI, and blast them down the wire
            Some(text_to_send) = ui_msg_rx.recv() => {
                if let Some(ref mut stream) = active_stream {
                    if let Err(e) = stream.write_all(text_to_send.as_bytes()).await {
                        let _ = tx.send(AppEvent::ErrorOccurred(format!("Failed to send data: {}", e))).await;
                    }
                }
            }
        }
    }
}