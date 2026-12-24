use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::auth::{sign_jwt, JwtClaims, ROLE_CUSTOMER};
use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::constants::roles::ACTOR_SYSTEM;
use crate::domain::ledger::ENTRY_WELCOME_BONUS;
use crate::repositories::{
    loyalty_rule_repository, member_repository, open_api_repository, tenant_repository,
};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::member_service::dtos::member_dto::ConsentRequest;
use crate::services::workflow_service::dispatch_workflow_event;
use crate::state::AppState;

pub async fn submit_app_consent(
    state: &AppState,
    tenant_id: Uuid,
    existing_member_id: Option<Uuid>,
    payload: ConsentRequest,
) -> Result<(String, Value), AppError> {
    try_service("app_consent_service::submit_app_consent", async {
        let tx = state.db.begin().await?;

        let requested_name = payload
            .full_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let requested_phone = payload
            .phone
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let existing_by_phone = if let Some(ph) = requested_phone {
            open_api_repository::find_member_by_phone(&tx, tenant_id, ph)
                .await?
                .map(|(id, _, _, _)| id)
        } else {
            None
        };

        let mut is_existing_login = false;
        let member_id = if let Some(found_id) = existing_by_phone {
            is_existing_login = true;
            member_repository::update_member_consent(
                &tx,
                found_id,
                tenant_id,
                requested_name,
                None,
            )
            .await?;
            found_id
        } else if let Some(mid) = existing_member_id {
            member_repository::update_member_consent(
                &tx,
                mid,
                tenant_id,
                requested_name,
                requested_phone,
            )
            .await?;
            mid
        } else {
            let full_name = requested_name.unwrap_or_else(|| t("svc.member.default_new_name"));
            let tenant_code = tenant_repository::fetch_tenant_code(&tx, tenant_id).await?;
            let prefix: String = tenant_code.chars().take(2).collect();
            let suffix = &Uuid::new_v4().to_string().replace('-', "")[..4].to_uppercase();
            let member_code = format!("MBR-{prefix}-{suffix}");

            member_repository::insert_member(
                &tx,
                tenant_id,
                &member_code,
                full_name,
                requested_phone,
                "STANDARD",
            )
            .await?
        };

        let already_received = member_repository::count_member_ledger_by_type(
            &tx,
            tenant_id,
            member_id,
            ENTRY_WELCOME_BONUS,
        )
        .await?;

        let mut welcome_awarded = 0i64;
        if already_received == 0 {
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
                        calculation_trace: Some(
                            json!({ "campaign": camp_code, "bonus_points": bonus_pts }),
                        ),
                        idempotency_key: Some(&format!("welcome:{member_id}")),
                        reason: &camp_name,
                        actor_role: ACTOR_SYSTEM,
                        actor_id: &camp_code,
                        expires_at: Some(
                            Utc::now() + Duration::days(i64::from(rule.point_expiry_days)),
                        ),
                    },
                )
                .await?;
                welcome_awarded = bonus_pts;
            }
        }

        let member = member_repository::find_member_full_by_id(&tx, member_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;

        tx.commit().await?;

        let claims = JwtClaims {
            sub: format!("member:{member_id}"),
            tenant_id,
            role: ROLE_CUSTOMER.to_string(),
            store_id: None,
            member_id: Some(member_id),
            is_guest: false,
            exp: (Utc::now() + Duration::hours(state.config.jwt_expires_hours)).timestamp(),
        };
        let token = sign_jwt(&claims, &state.config.jwt_secret)?;

        if welcome_awarded > 0 {
            state.realtime.publish(
                POINTS_EARNED,
                Some(tenant_id),
                Some(member_id),
                json!({
                    "points_delta": welcome_awarded,
                    "available_after": member.available_points,
                    "reason": t("svc.member.welcome_reason")
                }),
            );
        }

        let msg = if welcome_awarded > 0 {
            t_args(
                "svc.member.consent_with_bonus",
                &[&welcome_awarded.to_string()],
            )
        } else {
            ts("svc.member.consent_ok")
        };

        let _ = dispatch_workflow_event(
            state,
            tenant_id,
            "trigger.member_registered",
            &format!("reg:{member_id}"),
            Some(member_id),
            json!({ "member_code": member.member_code }),
        )
        .await;

        Ok((
            msg,
            json!({
                "token": token,
                "welcome_points_awarded": welcome_awarded,
                "existing_member": is_existing_login,
                "member": member
            }),
        ))
    })
    .await
}
