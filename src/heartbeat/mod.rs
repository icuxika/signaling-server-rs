use std::sync::Arc;
use std::time::Duration;
use tracing::info;

use crate::session::SessionManager;

pub async fn start_heartbeat_task(session_manager: Arc<SessionManager>, interval_secs: u64) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(interval_secs));
        info!("开始会话死亡定时检测任务");

        loop {
            interval.tick().await;
            let sessions = session_manager.get_all_sessions();
            if sessions.is_empty() {
                info!("没有用户在线");
            } else {
                for session in sessions {
                    if !session.send_ping() {
                        session_manager.close_session(&session.session_id);
                        info!("用户 {} 超时下线", session.user_id);
                    }
                }
            }
        }
    });
}
