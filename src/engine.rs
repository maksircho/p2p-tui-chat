use std::net::SocketAddr;

/// All possible actions and events that can happen in our app.
/// This acts as the universal language between UI, Network, and Core.
#[derive(Debug, Clone)]
pub enum AppEvent {
    // Discovery Events
    PeerDiscovered { name: String, addr: SocketAddr },
    
    // Command Events (Typed by user)
    CreateRoom { room_name: String },
    JoinRoom(SocketAddr),
    LeaveRoom,
    
    // UI & Messaging Events
    UserSentMessage(String),
    NetworkMessageReceived { from: SocketAddr, text: String },
    
    // Error Handling
    ErrorOccurred(String),
}
