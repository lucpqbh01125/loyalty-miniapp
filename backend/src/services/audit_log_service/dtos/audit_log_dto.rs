use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AuditLogQuery {
    pub action: Option<String>,
    pub actor_role: Option<String>,
}
