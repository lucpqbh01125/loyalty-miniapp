use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::domain::ledger::ENTRY_WELCOME_BONUS;
use crate::repositories::{loyalty_rule_repository, member_repository, tenant_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::member_service::dtos::member_dto::CreateMemberRequest;
use crate::state::AppState;

pub async fn create_member_shared(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: CreateMemberRequest,
    allow_custom_tier: bool,
) -> Result<Value, AppError> {
    try_service("member_onboarding_service::create_member_shared", async {
        let tier = if allow_custom_tier {
            let requested = payload
                .tier
                .as_deref()
                .unwrap_or("STANDARD")
                .trim()
                .to_uppercase();
            if matches!(requested.as_str(), "STANDARD" | "GOLD" | "DIAMOND") {
                requested
            } else {
                return Err(AppError::Validation(ts("svc.member.tier_invalid_list")));
            }
        } else {
            "STANDARD".to_string()
        };

        let tx = state.db.begin().await?;
        if let Some((_, existing_code)) =
            member_repository::find_member_by_phone(&tx, tenant_id, &payload.phone).await?
        {
            return Err(AppError::Conflict(t_args(
                "svc.member.phone_exists_code",
                &[&payload.phone, &existing_code],
            )));
        }

        let tenant_code = tenant_repository::fetch_tenant_code(&tx, tenant_id).await?;
        let prefix: String = tenant_code.chars().take(2).collect();
        let suffix = &Uuid::new_v4().to_string().replace('-', "")[..4].to_uppercase();
        let member_code = format!("MBR-{prefix}-{suffix}");

        let member_id = member_repository::insert_member(
            &tx,
            tenant_id,
            &member_code,
            &payload.full_name,
            Some(&payload.phone),
            &tier,
        )
        .await?;

        let mut welcome_awarded = 0i64;
        if payload.grant_welcome_bonus.unwrap_or(true) {
            if let Some((camp_code, camp_name, bonus_pts)) =
                member_repository::find_active_welcome_campaign(&tx, tenant_id).await?
            {
                let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
                append_ledger_and_update_member(
                    &tx,
                    LedgerAppendInput {
                        tenant_id,
                        member_id,
                        entry_type: ENTRY_WELCOME_BONUS,
                        points_delta: bonus_pts,
                        locked_delta: 0,
                        lifetime_delta: bonus_pts,
                        spent_delta_vnd: 0,
                        ref_type: "CAMPAIGN",
                        ref_id: &camp_code,
                        rule_version: Some(rule.version),
                        calculation_trace: Some(json!({
                            "campaign": camp_code,
                            "bonus_points": bonus_pts,
                            "source": actor_role
                        })),
                        idempotency_key: Some(&format!("welcome:{member_id}")),
                        reason: &camp_name,
                        actor_role,
                        actor_id,
                        expires_at: Some(
                            Utc::now() + Duration::days(i64::from(rule.point_expiry_days)),
                        ),
                    },
                )
                .await?;
                welcome_awarded = bonus_pts;
                if allow_custom_tier && tier != "STANDARD" {
                    member_repository::set_member_tier(&tx, member_id, tenant_id, &tier).await?;
                }
            }
        }

        let member = member_repository::find_member_full_by_id(&tx, member_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "MEMBER_CREATED",
            "MEMBER",
            &member.member_code,
            &t_args("svc.member.audit_registered", &[&member.full_name, &payload.phone]),
            None,
            Some(json!({
                "member_id": member.id,
                "member_code": member.member_code,
                "phone": member.phone,
                "tier": member.tier,
                "welcome_points": welcome_awarded
            })),
        )
        .await?;

        tx.commit().await?;

        let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let tier_mult = rule.to_rule_config().multiplier_for_tier(&member.tier);

        if welcome_awarded > 0 {
            state.realtime.publish(
                POINTS_EARNED,
                Some(tenant_id),
                Some(member.id),
                json!({
                    "points_delta": welcome_awarded,
                    "available_after": member.available_points,
                    "reason": t_args("svc.member.welcome_event_reason", &[&member.full_name])
                }),
            );
        }

        Ok(json!({
            "member": member,
            "tier_multiplier": tier_mult,
            "welcome_points_awarded": welcome_awarded
        }))
    })
    .await
}
