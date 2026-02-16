use axum::extract::ws::Message as WsMessage;
use std::sync::atomic::{AtomicU64, Ordering};
use tracing::info;

pub struct ManageableSession {
    pub session_id: String,
    pub user_id: u64,
    #[allow(dead_code)]
    pub client_type: i32,
    sender: tokio::sync::mpsc::UnboundedSender<WsMessage>,
    ping_count: AtomicU64,
    pong_count: AtomicU64,
}

impl ManageableSession {
    pub fn new(
        session_id: String,
        user_id: u64,
        client_type: i32,
        sender: tokio::sync::mpsc::UnboundedSender<WsMessage>,
    ) -> Self {
        Self {
            session_id,
            user_id,
            client_type,
            sender,
            ping_count: AtomicU64::new(0),
            pong_count: AtomicU64::new(0),
        }
    }

    pub fn send_text(&self, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(WsMessage::Text(message.into()))?;
        Ok(())
    }

    pub fn send_ping(&self) -> bool {
        if self.sender.send(WsMessage::Ping(vec![].into())).is_err() {
            return false;
        }
        self.ping_count.fetch_add(1, Ordering::SeqCst);
        !self.is_offline()
    }

    pub fn on_pong(&self) {
        self.pong_count.fetch_add(1, Ordering::SeqCst);
    }

    pub fn is_offline(&self) -> bool {
        let ping = self.ping_count.load(Ordering::SeqCst);
        let pong = self.pong_count.load(Ordering::SeqCst);
        info!("[{}] ping: {}, pong: {}", self.user_id, ping, pong);
        ping.saturating_sub(pong) > 3
    }
}
