use chrono::{DateTime, Duration, Utc};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, FromQueryResult, IntoActiveModel, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, Statement, Value as SeaValue,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{Member, Reward, Workflow, WorkflowExecution};
use crate::models::entities::{member, reward, workflow, workflow_execution};
use crate::models::workflow::{MemberWorkflowSnapshot, PlatformWorkflowItemView};
use crate::repositories::base_repository::BaseRepository;

pub async fn list_active_workflows_for_trigger<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    trigger_type: &str,
) -> Result<Vec<workflow::Model>, AppError> {
    Ok(BaseRepository::<Workflow>::query_for_tenant(tenant_id)
        .filter(workflow::Column::Status.eq("ACTIVE"))
        .filter(workflow::Column::TriggerType.eq(trigger_type))
        .order_by_asc(workflow::Column::ExecutionPriority)
        .order_by_asc(workflow::Column::CreatedAt)
        .all(db)
        .await?)
}

pub async fn execution_exists_for_event<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Uuid,
    trigger_event_id: &str,
) -> Result<bool, AppError> {
    let count = BaseRepository::<WorkflowExecution>::query_for_tenant(tenant_id)
        .filter(workflow_execution::Column::WorkflowId.eq(workflow_id))
        .filter(workflow_execution::Column::TriggerEventId.eq(trigger_event_id))
        .count(db)
        .await?;
    Ok(count > 0)
}

pub async fn is_blocked_by_reentry<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Uuid,
    member_id: Uuid,
    policy: &str,
    cooldown_days: i32,
) -> Result<bool, AppError> {
    if policy == "ALLOW_ALWAYS" {
        return Ok(false);
    }
    let mut q = BaseRepository::<WorkflowExecution>::query_for_tenant(tenant_id)
        .filter(workflow_execution::Column::WorkflowId.eq(workflow_id))
        .filter(workflow_execution::Column::MemberId.eq(member_id))
        .filter(workflow_execution::Column::Status.is_in(["COMPLETED", "WAITING", "RUNNING"]));
    if policy == "COOLDOWN_DAYS" && cooldown_days > 0 {
        let cutoff = Utc::now() - Duration::days(i64::from(cooldown_days));
        q = q.filter(workflow_execution::Column::StartedAt.gte(cutoff));
    }
    Ok(q.count(db).await? > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_execution<C: ConnectionTrait>(
    db: &C, tenant_id: Uuid, wf: &workflow::Model, member_id: Option<Uuid>, member_code: Option<String>,
    trigger_type: &str, trigger_event_id: &str, status: &str, context_json: Value,
) -> Result<workflow_execution::Model, AppError> {
    BaseRepository::<WorkflowExecution>::create(db, workflow_execution::ActiveModel {
        id: Set(Uuid::new_v4()), tenant_id: Set(tenant_id), workflow_id: Set(wf.id),
        workflow_code: Set(wf.code.clone()), workflow_name: Set(wf.name.clone()),
        version_number: Set(wf.current_version.max(1)), member_id: Set(member_id),
        member_code: Set(member_code), trigger_type: Set(trigger_type.to_owned()),
        trigger_event_id: Set(trigger_event_id.to_owned()), status: Set(status.to_owned()),
        current_node_id: Set(None), wake_at: Set(None), points_delta: Set(0),
        vouchers_issued: Set(0), notifications_sent: Set(0), context_json: Set(context_json),
        step_logs_json: Set(serde_json::json!([])), error_message: Set(String::new()),
        started_at: Set(Utc::now()), finished_at: Set(None),
    }).await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_execution<C: ConnectionTrait>(
    db: &C,
    exec: workflow_execution::Model,
    status: &str,
    current_node_id: Option<String>,
    wake_at: Option<DateTime<Utc>>,
    points_delta: i64,
    vouchers_issued: i32,
    notifications_sent: i32,
    context_json: Value,
    step_logs_json: Value,
    error_message: &str,
) -> Result<workflow_execution::Model, AppError> {
    let finished_at = if matches!(status, "COMPLETED" | "FAILED" | "CANCELLED") {
        Some(Utc::now())
    } else {
        None
    };
    let mut active = exec.into_active_model();
    active.status = Set(status.to_owned());
    active.current_node_id = Set(current_node_id);
    active.wake_at = Set(wake_at);
    active.points_delta = Set(points_delta);
    active.vouchers_issued = Set(vouchers_issued);
    active.notifications_sent = Set(notifications_sent);
    active.context_json = Set(context_json);
    active.step_logs_json = Set(step_logs_json);
    active.error_message = Set(error_message.to_owned());
    active.finished_at = Set(finished_at);
    BaseRepository::<WorkflowExecution>::update(db, active).await
}

pub async fn bump_workflow_stats<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Uuid,
    succeeded: bool,
) -> Result<(), AppError> {
    if let Some(wf) = BaseRepository::<Workflow>::find_by_id_scoped(db, tenant_id, workflow_id).await? {
        let mut active = wf.clone().into_active_model();
        active.total_runs = Set(wf.total_runs + 1);
        if succeeded {
            active.success_runs = Set(wf.success_runs + 1);
        } else {
            active.failed_runs = Set(wf.failed_runs + 1);
        }
        active.last_run_at = Set(Some(Utc::now()));
        BaseRepository::<Workflow>::update(db, active).await?;
    }
    Ok(())
}

pub async fn list_executions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Option<Uuid>,
    status: Option<&str>,
    limit: u64,
) -> Result<Vec<workflow_execution::Model>, AppError> {
    let mut q = BaseRepository::<WorkflowExecution>::query_for_tenant(tenant_id);
    if let Some(wid) = workflow_id {
        q = q.filter(workflow_execution::Column::WorkflowId.eq(wid));
    }
    if let Some(st) = status.map(str::trim).filter(|s| !s.is_empty() && *s != "ALL") {
        q = q.filter(workflow_execution::Column::Status.eq(st.to_ascii_uppercase()));
    }
    Ok(q.order_by_desc(workflow_execution::Column::StartedAt)
        .limit(limit.clamp(1, 100))
        .all(db)
        .await?)
}

pub async fn find_execution_scoped<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    exec_id: Uuid,
) -> Result<Option<workflow_execution::Model>, AppError> {
    BaseRepository::<WorkflowExecution>::find_by_id_scoped(db, tenant_id, exec_id).await
}

pub async fn claim_due_waiting_executions<C: ConnectionTrait>(
    db: &C,
    limit: u64,
) -> Result<Vec<workflow_execution::Model>, AppError> {
    Ok(BaseRepository::<WorkflowExecution>::query()
        .filter(workflow_execution::Column::Status.eq("WAITING"))
        .filter(workflow_execution::Column::WakeAt.lte(Utc::now()))
        .order_by_asc(workflow_execution::Column::WakeAt)
        .limit(limit.clamp(1, 50))
        .all(db)
        .await?)
}

pub async fn fetch_member_workflow_snapshot<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Option<MemberWorkflowSnapshot>, AppError> {
    let sql = "SELECT m.id, m.member_code, m.full_name, m.phone, m.tier, \
        m.available_points, m.lifetime_points, m.total_spent_vnd, \
        (m.referred_by_member_id IS NOT NULL) AS has_referrer, \
        COALESCE((SELECT COUNT(*) FROM pos_bills b WHERE b.tenant_id = m.tenant_id AND b.member_id = m.id AND b.status = 'COMPLETED'), 0) AS orders_count, \
        COALESCE(EXTRACT(DAY FROM (NOW() - COALESCE((SELECT MAX(b.created_at) FROM pos_bills b WHERE b.tenant_id = m.tenant_id AND b.member_id = m.id AND b.status = 'COMPLETED'), m.created_at)))::BIGINT, 0) AS inactive_days \
        FROM members m WHERE m.tenant_id = $1 AND m.id = $2";
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        vec![SeaValue::from(tenant_id), SeaValue::from(member_id)],
    );
    Ok(MemberWorkflowSnapshot::find_by_statement(stmt).one(db).await?)
}

pub async fn list_active_member_ids_for_tenant<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    limit: u64,
) -> Result<Vec<Uuid>, AppError> {
    let rows = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::IsActive.eq(true))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .limit(limit.clamp(1, 50))
        .all(db)
        .await?;
    Ok(rows.into_iter().map(|m| m.id).collect())
}

pub async fn find_reward_for_voucher_action<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    reward_code: Option<&str>,
) -> Result<Option<reward::Model>, AppError> {
    let mut q = BaseRepository::<Reward>::query_for_tenant(tenant_id)
        .filter(reward::Column::IsActive.eq(true));
    if let Some(code) = reward_code.map(str::trim).filter(|s| !s.is_empty()) {
        q = q.filter(reward::Column::Code.eq(code.to_ascii_uppercase()));
    }
    Ok(q.order_by_asc(reward::Column::PointsCost).one(db).await?)
}

pub async fn fetch_platform_workflows_overview<C: ConnectionTrait>(
    db: &C,
    limit: i64,
) -> Result<Vec<PlatformWorkflowItemView>, AppError> {
    let sql = "SELECT w.id, w.tenant_id, t.code AS tenant_code, t.name AS tenant_name, \
        w.code, w.name, w.trigger_type, w.status, w.current_version, \
        w.total_runs, w.success_runs, w.failed_runs, w.last_run_at \
        FROM workflows w JOIN tenants t ON t.id = w.tenant_id \
        ORDER BY w.updated_at DESC LIMIT $1";
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        vec![SeaValue::from(limit.clamp(1, 200))],
    );
    Ok(PlatformWorkflowItemView::find_by_statement(stmt).all(db).await?)
}
