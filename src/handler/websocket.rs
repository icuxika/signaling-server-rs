use axum::{
    extract::{
        Query, State,
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

use crate::message::{Message, MessageType};
use crate::session::SessionManager;

#[derive(Debug, Deserialize)]
pub struct ConnectParams {
    token: Option<String>,
    #[serde(rename = "clientType")]
    client_type: Option<i32>,
    #[allow(dead_code)]
    user_id: Option<u64>,
}

#[derive(Clone)]
pub struct AppState {
    pub session_manager: Arc<SessionManager>,
}

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<ConnectParams>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    if params.token.is_none() || params.client_type.is_none() {
        return axum::response::Response::builder()
            .status(axum::http::StatusCode::BAD_REQUEST)
            .body(axum::body::Body::from("Missing required parameters"))
            .unwrap();
    }

    ws.on_upgrade(move |socket| handle_socket(socket, state, params.client_type.unwrap()))
}

async fn handle_socket(socket: WebSocket, state: AppState, client_type: i32) {
    let (mut ws_sender, mut ws_receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<WsMessage>();

    let session_id = uuid::Uuid::new_v4().to_string();
    let user_id = state
        .session_manager
        .open_session(session_id.clone(), client_type, tx.clone());

    let online_user_ids = state.session_manager.get_online_user_ids();
    if let Ok(content) = serde_json::to_string(&online_user_ids) {
        let msg = Message::new(0, user_id, content, MessageType::AfterConnectionEstablished);
        if let Ok(json) = serde_json::to_string(&msg) {
            let _ = tx.send(WsMessage::Text(json.into()));
        }
    }

    state.session_manager.broadcast_online_users(Some(user_id));

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    let session_manager = state.session_manager.clone();
    let session_id_clone = session_id.clone();
    let recv_task = tokio::spawn(async move {
        while let Some(msg) = ws_receiver.next().await {
            match msg {
                Ok(WsMessage::Text(text)) => {
                    let text_str = text.to_string();
                    if let Ok(msg) = serde_json::from_str::<Message>(&text_str) {
                        info!("收到消息: {:?}", msg);
                        if msg.receiver_id != 0 {
                            session_manager.send_message_to_user(msg.receiver_id, &text_str);
                        }
                    }
                }
                Ok(WsMessage::Ping(_)) => {
                    let _ = tx.send(WsMessage::Pong(vec![].into()));
                }
                Ok(WsMessage::Pong(_)) => {
                    if let Some(session) = session_manager.get_session(&session_id_clone) {
                        session.on_pong();
                    }
                }
                Ok(WsMessage::Close(_)) => {
                    break;
                }
                Err(_) => {
                    break;
                }
                _ => {}
            }
        }
    });

    tokio::select! {
        _ = send_task => {}
        _ = recv_task => {}
    }

    state.session_manager.close_session(&session_id);
    state.session_manager.broadcast_online_users(None);
}
