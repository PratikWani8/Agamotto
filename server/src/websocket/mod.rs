use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use chrono::{DateTime, Utc};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::auth::sessions::is_session_valid;
use crate::security::redaction::redact_json_value;
use crate::storage::LocalLedger;

const BROADCAST_CAPACITY: usize = 512;
const HEARTBEAT_INTERVAL_SECS: u64 = 25;
const SESSION_CHECK_INTERVAL_SECS: u64 = 15;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsEvent {
    pub event: String,
    pub timestamp: DateTime<Utc>,
    pub data: serde_json::Value,
}

impl WsEvent {
    pub fn new(event: impl Into<String>, data: serde_json::Value) -> Self {
        Self {
            event: event.into(),
            timestamp: Utc::now(),
            data: redact_json_value(&data),
        }
    }
}

#[derive(Clone)]
pub struct EventBroadcaster {
    sender: broadcast::Sender<WsEvent>,
}

impl EventBroadcaster {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(BROADCAST_CAPACITY);
        Self { sender }
    }

    pub fn emit(&self, event_name: impl Into<String>, data: serde_json::Value) {
        let event = WsEvent::new(event_name, data);
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WsEvent> {
        self.sender.subscribe()
    }
}

impl Default for EventBroadcaster {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    broadcaster: EventBroadcaster,
    ledger: Arc<LocalLedger>,
    session_id: Option<String>,
    idle_timeout_secs: i64,
) -> Response {
    ws.on_upgrade(move |socket| {
        handle_socket(socket, broadcaster, ledger, session_id, idle_timeout_secs)
    })
}

async fn handle_socket(
    socket: WebSocket,
    broadcaster: EventBroadcaster,
    ledger: Arc<LocalLedger>,
    session_id: Option<String>,
    idle_timeout_secs: i64,
) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = broadcaster.subscribe();
    let mut heartbeat = tokio::time::interval(Duration::from_secs(HEARTBEAT_INTERVAL_SECS));
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut session_check = tokio::time::interval(Duration::from_secs(SESSION_CHECK_INTERVAL_SECS));
    session_check.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let hello = WsEvent::new(
        "system.connected",
        serde_json::json!({
            "service": "agamotto",
            "status": "connected"
        }),
    );
    if let Ok(text) = serde_json::to_string(&hello) {
        let _ = sender.send(Message::Text(text.into())).await;
    }

    loop {
        tokio::select! {
            biased;
            maybe_msg = receiver.next() => {
                match maybe_msg {
                    Some(Ok(Message::Ping(payload))) => {
                        if sender.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Pong(_))) => {}
                    Some(Ok(Message::Text(txt))) => {
                        if txt.trim().eq_ignore_ascii_case("ping") {
                            let pong_evt = WsEvent::new("system.pong", serde_json::json!({}));
                            if let Ok(encoded) = serde_json::to_string(&pong_evt) {
                                if sender.send(Message::Text(encoded.into())).await.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(err)) => {
                        tracing::debug!(error = %err, "websocket client error; disconnecting");
                        break;
                    }
                    _ => {}
                }
            }
            evt = rx.recv() => {
                match evt {
                    Ok(event) => {
                        if let Ok(encoded) = serde_json::to_string(&event) {
                            if sender.send(Message::Text(encoded.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        let notice = WsEvent::new(
                            "system.lagged",
                            serde_json::json!({ "skipped_events": skipped }),
                        );
                        if let Ok(encoded) = serde_json::to_string(&notice) {
                            if sender.send(Message::Text(encoded.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = session_check.tick() => {
                if let Some(ref sid) = session_id {
                    let valid = ledger
                        .get_auth_session(sid)
                        .ok()
                        .flatten()
                        .is_some_and(|s| is_session_valid(&s, Utc::now(), idle_timeout_secs));
                    if !valid {
                        let expired_evt = WsEvent::new(
                            "auth.session.expired",
                            serde_json::json!({ "reason": "Session revoked or expired" }),
                        );
                        if let Ok(encoded) = serde_json::to_string(&expired_evt) {
                            let _ = sender.send(Message::Text(encoded.into())).await;
                        }
                        break;
                    }
                }
            }
            _ = heartbeat.tick() => {
                if sender.send(Message::Ping(Vec::new().into())).await.is_err() {
                    break;
                }
            }
        }
    }

    let _ = sender.close().await;
}
