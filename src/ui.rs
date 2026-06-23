use crate::engine::AppEvent;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;
use tokio::sync::mpsc::{Sender, Receiver};

pub fn run(tx: Sender<AppEvent>, mut to_ui_rx: Receiver<String>) -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Terminal Raw Mode
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // State Buffers
    let mut current_input = String::new();
    let mut chat_history: Vec<String> = Vec::new();

    // Main UI Interactive Loop
    loop {
        // Non-blocking check for new background messages
        while let Ok(new_msg) = to_ui_rx.try_recv() {
            chat_history.push(new_msg);
        }

        // Render Screen Layout
        terminal.draw(|f| {
            let size = f.size();
            
            // Slice the screen vertically into 3 layers
            // We expanded the top panel to Length(7) so all explanations fit cleanly!
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(7), // 1. Top Panel: Expanded Command Guide
                    Constraint::Min(1),    // 2. Middle Panel: Dynamic Chat Feed
                    Constraint::Length(3), // 3. Bottom Panel: Typing Field
                ])
                .split(size);

            // SECTION 1: Permanent Command Guide & Explanations
            let guide_text = concat!(
                "🚀 P2P TERMINAL ENGINE — QUICK REFERENCE GUIDE\n",
                "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n",
                "• /connect <IP>:<PORT>  -> Manually dials an external peer over WAN (Global Internet).\n",
                "• /nick <USERNAME>      -> Changes your display name identifier on the network.\n",
                "• ESC Key               -> Drops active network streams, safely closes room, and exits.\n",
                "• Automatic LAN         -> Background UDP radar runs silently. Local Wi-Fi peers link automatically!"
            );
            
            let welcome_block = Paragraph::new(guide_text)
                .block(Block::default().title(" System Command Guide ").borders(Borders::ALL));
            f.render_widget(welcome_block, chunks[0]);

            // SECTION 2: Chat Feed
            let history_content = chat_history.join("\n");
            let chat_paragraph = Paragraph::new(history_content)
                .block(Block::default().title(" 🌐 Chat Room Feed ").borders(Borders::ALL));
            f.render_widget(chat_paragraph, chunks[1]);

            // SECTION 3: Input Field
            let input_paragraph = Paragraph::new(format!("> {}", current_input))
                .block(Block::default().title(" Input Box ").borders(Borders::ALL));
            f.render_widget(input_paragraph, chunks[2]);
        })?;

        // Capture Keyboard Inputs
        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Esc => {
                        let _ = tx.try_send(AppEvent::LeaveRoom);
                        break;
                    }
                    KeyCode::Char(c) => {
                        current_input.push(c);
                    }
                    KeyCode::Backspace => {
                        current_input.pop();
                    }
                    KeyCode::Enter => {
                        if !current_input.is_empty() {
                            if current_input.starts_with("/connect ") {
                                let addr_str = current_input.strip_prefix("/connect ").unwrap_or("").trim();
                                if let Ok(target_addr) = addr_str.parse::<std::net::SocketAddr>() {
                                    let _ = tx.try_send(AppEvent::JoinRoom(target_addr));
                                } else {
                                    let _ = tx.try_send(AppEvent::ErrorOccurred("❌ Format error! Use: /connect IP:PORT".to_string()));
                                }
                            } else {
                                let _ = tx.try_send(AppEvent::UserSentMessage(current_input.clone()));
                            }
                            current_input.clear();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Cleanup Terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}