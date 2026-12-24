use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct RealtimeEvent {
    pub event_type: String,
    pub tenant_id: Option<Uuid>,
    pub member_id: Option<Uuid>,
    pub payload: Value,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct RealtimeHub {
    sender: broadcast::Sender<RealtimeEvent>,
}

impl RealtimeHub {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(512);
        Self { sender }
    }

    pub fn publish(
        &self,
        event_type: impl Into<String>,
        tenant_id: Option<Uuid>,
        member_id: Option<Uuid>,
        payload: Value,
    ) {
        let event = RealtimeEvent {
            event_type: event_type.into(),
            tenant_id,
            member_id,
            payload,
            occurred_at: Utc::now(),
        };
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<RealtimeEvent> {
        self.sender.subscribe()
    }
}

impl Default for RealtimeHub {
    fn default() -> Self {
        Self::new()
    }
}
