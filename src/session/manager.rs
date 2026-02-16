use axum::extract::ws::Message as WsMessage;
use dashmap::DashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tracing::info;

use super::manageable::ManageableSession;
use crate::message::{Message, MessageType};

static ID_GENERATOR: AtomicU64 = AtomicU64::new(0);

fn generate_user_id() -> u64 {
    ID_GENERATOR.fetch_add(1, Ordering::SeqCst) + 1
}

pub struct SessionManager {
    user_sessions: DashMap<u64, Vec<Arc<ManageableSession>>>,
    session_map: DashMap<String, Arc<ManageableSession>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            user_sessions: DashMap::new(),
            session_map: DashMap::new(),
        }
    }

    pub fn open_session(
        &self,
        session_id: String,
        client_type: i32,
        sender: tokio::sync::mpsc::UnboundedSender<WsMessage>,
    ) -> u64 {
        let user_id = generate_user_id();
        let session = Arc::new(ManageableSession::new(
            session_id.clone(),
            user_id,
            client_type,
            sender,
        ));

        self.session_map.insert(session_id, session.clone());
        self.user_sessions
            .entry(user_id)
            .or_insert_with(Vec::new)
            .push(session);

        info!("用户 {} 上线了", user_id);
        user_id
    }

    pub fn close_session(&self, session_id: &str) -> Option<u64> {
        if let Some((_, session)) = self.session_map.remove(session_id) {
            let user_id = session.user_id;
            if let Some(mut sessions) = self.user_sessions.get_mut(&user_id) {
                sessions.retain(|s| s.session_id != session_id);
                if sessions.is_empty() {
                    drop(sessions);
                    self.user_sessions.remove(&user_id);
                }
            }
            info!("用户 {} 下线了", user_id);
            return Some(user_id);
        }
        None
    }

    pub fn get_online_user_ids(&self) -> Vec<u64> {
        self.user_sessions
            .iter()
            .map(|entry| *entry.key())
            .collect()
    }

    pub fn get_all_sessions(&self) -> Vec<Arc<ManageableSession>> {
        self.session_map
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn send_message_to_user(&self, user_id: u64, message: &str) {
        if let Some(sessions) = self.user_sessions.get(&user_id) {
            for session in sessions.iter() {
                if let Err(e) = session.send_text(message) {
                    tracing::error!("发送消息失败: {}", e);
                }
            }
        }
    }

    pub fn broadcast_online_users(&self, exclude_user_id: Option<u64>) {
        let online_user_ids = self.get_online_user_ids();
        if let Ok(content) = serde_json::to_string(&online_user_ids) {
            for session in self.get_all_sessions() {
                if let Some(exclude) = exclude_user_id {
                    if session.user_id == exclude {
                        continue;
                    }
                }
                let msg = Message::new(
                    0,
                    session.user_id,
                    content.clone(),
                    MessageType::UpdateOnlineUser,
                );
                if let Ok(json) = serde_json::to_string(&msg) {
                    let _ = session.send_text(&json);
                }
            }
        }
    }

    pub fn get_session(&self, session_id: &str) -> Option<Arc<ManageableSession>> {
        self.session_map.get(session_id).map(|s| s.clone())
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
