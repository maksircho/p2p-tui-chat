use crate::engine::AppEvent;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::mpsc::Sender;
use tokio::time::sleep;

pub async fn start(tx: Sender<AppEvent>) {
    // 1. Bind a UDP socket to port 8888 on all local network interfaces
    let socket = match UdpSocket::bind("0.0.0.0:8888").await {
        Ok(s) => s,
        Err(e) => {
            let _ = tx.send(AppEvent::ErrorOccurred(format!("UDP Bind Error: {}", e))).await;
            return;
        }
    };

    // 2. Enable broadcasting capabilities on this socket
    if let Err(e) = socket.set_broadcast(true) {
        let _ = tx.send(AppEvent::ErrorOccurred(format!("UDP Broadcast Enable Error: {}", e))).await;
        return;
    }

    // Wrap the socket in an Arc (Atomic Reference Counter) so we can safely 
    // share it between our background Broadcaster and Listener tasks.
    let socket = Arc::new(socket);
    
    // Create a unique random ID for this running instance to ignore our own broadcasts
    let my_unique_id = format!("peer_{}", rand_id());

    // --- TASK 1: THE BROADCASTER (The Lighthouse) ---
    let socket_tx = socket.clone();
    let my_id_clone = my_unique_id.clone();
    tokio::spawn(async move {
        // 255.255.255.255 targets every device on the local network subnet
        let broadcast_addr: SocketAddr = "255.255.255.255:8888".parse().unwrap();
        
        loop {
            // Our payload format: "ROOM:<RoomName>:<TCP_Port>:<UniqueID>"
            // We claim we are hosting a chat on TCP port 9000 (we will build this next!)
            let broadcast_msg = format!("ROOM:firstZone:9000:{}", my_id_clone);
            
            if let Err(_) = socket_tx.send_to(broadcast_msg.as_bytes(), broadcast_addr).await {
                // If a broadcast fails (e.g. network interface dropped), we silently ignore it and retry later
            }
            
            // Shout every 3 seconds
            sleep(Duration::from_secs(3)).await;
        }
    });

    // --- TASK 2: THE LISTENER (The Radar) ---
    let socket_rx = socket.clone();
    tokio::spawn(async move {
        let mut buf = [0u8; 1024];
        
        loop {
            // Wait for any incoming UDP packet on port 8888
            match socket_rx.recv_from(&mut buf).await {
                Ok((len, src_addr)) => {
                    let raw_msg = String::from_utf8_lossy(&buf[..len]);
                    
                    // Parse the packet if it starts with our protocol header
                    if raw_msg.starts_with("ROOM:") {
                        let parts: Vec<&str> = raw_msg.split(':').collect();
                        
                        if parts.len() == 4 {
                            let room_name = parts[1].to_string();
                            let tcp_port_str = parts[2];
                            let sender_id = parts[3];

                            // Rule: If the sender ID matches ours, ignore it! It's just our own echo.
                            if sender_id == my_unique_id {
                                continue;
                            }

                            // Build the actual TCP address where this peer is hosting their chat room
                            if let Ok(tcp_port) = tcp_port_str.parse::<u16>() {
                                let mut peer_tcp_addr = src_addr;
                                peer_tcp_addr.set_port(tcp_port);

                                // Alert the engine that we successfully discovered a living room!
                                let _ = tx.send(AppEvent::PeerDiscovered {
                                    name: room_name,
                                    addr: peer_tcp_addr,
                                }).await;
                            }
                        }
                    }
                }
                Err(_) => {} // Ignore socket read errors and keep listening
            }
        }
    });
}

// A quick helper function to generate a simple unique identifier without adding heavy crates
fn rand_id() -> u16 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u16
}
