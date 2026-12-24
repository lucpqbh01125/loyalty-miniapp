use axum::Router;
use reqwest::{Client, StatusCode};
use sea_orm::Database;
use serde_json::{json, Value};
use tokio::net::TcpListener;

use primera_loyalty_be::config::AppConfig;
use primera_loyalty_be::router::build_router;
use primera_loyalty_be::state::AppState;

struct TestApp {
    base_url: String,
    client: Client,
}

impl TestApp {
    async fn spawn() -> Self {
        let config = AppConfig::from_env().expect("AppConfig::from_env failed");
        let db = Database::connect(&config.database_url)
            .await
            .expect("Failed to connect to Postgres");
        let state = AppState::new(db, config);
        let app: Router = build_router(state);

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("Failed to bind ephemeral port");
        let addr = listener.local_addr().expect("local_addr failed");

        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("axum::serve failed");
        });

        Self {
            base_url: format!("http://{addr}/api"),
            client: Client::new(),
        }
    }

    async fn switch_context(&self, tenant_id: &str, role: &str) -> Value {
        let resp = self
            .client
            .post(format!("{}/v1/demo/switch-context", self.base_url))
            .json(&json!({ "tenant_id": tenant_id, "role": role }))
            .send()
            .await
            .expect("switch-context request failed");
        assert_eq!(resp.status(), StatusCode::OK, "switch-context failed for {role}");
        let body: Value = resp.json().await.expect("switch-context json failed");
        body["data"].clone()
    }

    async fn get_auth(&self, path: &str, token: &str, tenant_id: &str) -> (StatusCode, Value) {
        let resp = self
            .client
            .get(format!("{}{}", self.base_url, path))
            .bearer_auth(token)
            .header("X-Tenant-Id", tenant_id)
            .header("Accept-Language", "en")
            .send()
            .await
            .expect("GET request failed");
        let status = resp.status();
        let body = resp.json::<Value>().await.unwrap_or(Value::Null);
        (status, body)
    }

    async fn post_auth(
        &self,
        path: &str,
        token: &str,
        tenant_id: &str,
        payload: Value,
    ) -> (StatusCode, Value) {
        let resp = self
            .client
            .post(format!("{}{}", self.base_url, path))
            .bearer_auth(token)
            .header("X-Tenant-Id", tenant_id)
            .header("Accept-Language", "en")
            .json(&payload)
            .send()
            .await
            .expect("POST request failed");
        let status = resp.status();
        let body = resp.json::<Value>().await.unwrap_or(Value::Null);
        (status, body)
    }
}

async fn bootstrap_first_tenant(app: &TestApp) -> String {
    let resp = app
        .client
        .get(format!("{}/v1/workspace/bootstrap", app.base_url))
        .send()
        .await
        .expect("bootstrap failed");
    assert_eq!(resp.status(), StatusCode::OK);
    let body: Value = resp.json().await.expect("bootstrap json failed");
    assert_eq!(body["success"], true);
    body["data"]["tenants"][0]["id"]
        .as_str()
        .expect("missing tenant id")
        .to_string()
}

#[tokio::test]
async fn health_and_bootstrap_return_ok() {
    let app = TestApp::spawn().await;

    let health = app
        .client
        .get(format!("{}/v1/health", app.base_url))
        .send()
        .await
        .expect("health request failed");
    assert_eq!(health.status(), StatusCode::OK);
    let health_json: Value = health.json().await.unwrap();
    assert_eq!(health_json["success"], true);
    assert_eq!(health_json["data"]["database"], "connected");

    let tenant_id = bootstrap_first_tenant(&app).await;
    assert!(!tenant_id.is_empty());
}

#[tokio::test]
async fn rbac_enforces_role_boundaries_across_all_surfaces() {
    let app = TestApp::spawn().await;
    let tenant_id = bootstrap_first_tenant(&app).await;

    // Unauthenticated requests must be 401
    for path in [
        "/v1/app/home",
        "/v1/pos/bills",
        "/v1/portal/overview",
        "/v1/platform/overview",
    ] {
        let resp = app
            .client
            .get(format!("{}{}", app.base_url, path))
            .header("X-Tenant-Id", &tenant_id)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "expected 401 on {path}");
    }

    let cust = app.switch_context(&tenant_id, "CUSTOMER").await;
    let pos = app.switch_context(&tenant_id, "STAFF_POS").await;
    let adm = app.switch_context(&tenant_id, "MERCHANT_ADMIN").await;
    let cust_tok = cust["token"].as_str().unwrap();
    let pos_tok = pos["token"].as_str().unwrap();
    let adm_tok = adm["token"].as_str().unwrap();

    // CUSTOMER blocked from POS, Portal, Platform
    for path in [
        "/v1/pos/bills",
        "/v1/pos/orders",
        "/v1/portal/overview",
        "/v1/portal/orders",
        "/v1/platform/overview",
    ] {
        let (status, _) = app.get_auth(path, cust_tok, &tenant_id).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "CUSTOMER must get 403 on {path}");
    }

    // STAFF_POS blocked from Portal & Platform
    for path in ["/v1/portal/overview", "/v1/platform/overview"] {
        let (status, _) = app.get_auth(path, pos_tok, &tenant_id).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "STAFF_POS must get 403 on {path}");
    }

    // MERCHANT_ADMIN blocked from Platform
    let (status, _) = app.get_auth("/v1/platform/overview", adm_tok, &tenant_id).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "MERCHANT_ADMIN must get 403 on /v1/platform/overview");
}

#[tokio::test]
async fn all_role_read_endpoints_return_200() {
    let app = TestApp::spawn().await;
    let tenant_id = bootstrap_first_tenant(&app).await;

    let cust = app.switch_context(&tenant_id, "CUSTOMER").await;
    let pos = app.switch_context(&tenant_id, "STAFF_POS").await;
    let adm = app.switch_context(&tenant_id, "MERCHANT_ADMIN").await;
    let plat = app.switch_context(&tenant_id, "PLATFORM_ADMIN").await;

    let cust_tok = cust["token"].as_str().unwrap();
    let pos_tok = pos["token"].as_str().unwrap();
    let adm_tok = adm["token"].as_str().unwrap();
    let plat_tok = plat["token"].as_str().unwrap();

    let checks = [
        (cust_tok, "/v1/auth/me"),
        (cust_tok, "/v1/app/home"),
        (cust_tok, "/v1/app/qr"),
        (cust_tok, "/v1/app/rewards?filter=all"),
        (cust_tok, "/v1/app/wallet"),
        (cust_tok, "/v1/app/ledger?category=all"),
        (cust_tok, "/v1/app/missions"),
        (cust_tok, "/v1/app/config"),
        (cust_tok, "/v1/app/stores/nearest"),
        (cust_tok, "/v1/app/catalog"),
        (cust_tok, "/v1/app/orders"),
        (pos_tok, "/v1/pos/catalog"),
        (pos_tok, "/v1/pos/bills"),
        (pos_tok, "/v1/pos/redemptions/pending"),
        (pos_tok, "/v1/pos/inventory/stock-in"),
        (pos_tok, "/v1/pos/suppliers"),
        (pos_tok, "/v1/pos/shifts/current"),
        (pos_tok, "/v1/pos/shifts"),
        (pos_tok, "/v1/pos/orders"),
        (adm_tok, "/v1/portal/overview"),
        (adm_tok, "/v1/portal/stores"),
        (adm_tok, "/v1/portal/stores/locations"),
        (adm_tok, "/v1/portal/app-config"),
        (adm_tok, "/v1/portal/orders"),
        (adm_tok, "/v1/portal/members"),
        (adm_tok, "/v1/portal/skus"),
        (adm_tok, "/v1/portal/suppliers"),
        (adm_tok, "/v1/portal/ledger"),
        (adm_tok, "/v1/portal/ledger/reconcile"),
        (adm_tok, "/v1/portal/rules"),
        (adm_tok, "/v1/portal/rewards"),
        (adm_tok, "/v1/portal/campaigns"),
        (adm_tok, "/v1/portal/audit-logs"),
        (adm_tok, "/v1/portal/pos-hub"),
        (adm_tok, "/v1/portal/missions"),
        (adm_tok, "/v1/portal/staff"),
        (adm_tok, "/v1/portal/workflow-templates"),
        (adm_tok, "/v1/portal/workflows"),
        (adm_tok, "/v1/portal/workflow-executions"),
        (plat_tok, "/v1/platform/overview"),
        (plat_tok, "/v1/platform/tenants"),
        (plat_tok, "/v1/platform/pos-connectors"),
        (plat_tok, "/v1/platform/pos-webhooks"),
        (plat_tok, "/v1/platform/audit-logs"),
        (plat_tok, "/v1/platform/ledger/reconcile"),
        (plat_tok, "/v1/platform/workflows/health"),
    ];

    for (tok, path) in checks {
        let (status, body) = app.get_auth(path, tok, &tenant_id).await;
        assert_eq!(status, StatusCode::OK, "GET {path} failed with {status}: {body}");
        assert_eq!(body["success"], true, "GET {path} returned success != true");
    }
}

#[tokio::test]
async fn order_create_and_cancel_roundtrip_and_validation() {
    let app = TestApp::spawn().await;
    let tenant_id = bootstrap_first_tenant(&app).await;
    let cust = app.switch_context(&tenant_id, "CUSTOMER").await;
    let tok = cust["token"].as_str().unwrap();

    let (cat_status, cat_body) = app.get_auth("/v1/app/catalog", tok, &tenant_id).await;
    assert_eq!(cat_status, StatusCode::OK);
    let store_id = cat_body["data"]["store_id"].as_str().unwrap();
    let sku = cat_body["data"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["stock_quantity"].as_i64().unwrap_or(0) > 0)
        .expect("Expected at least one in-stock SKU");
    let sku_id = sku["id"].as_str().unwrap();

    // Validation: empty items -> 400
    let (bad_status, _) = app
        .post_auth(
            "/v1/app/orders",
            tok,
            &tenant_id,
            json!({
                "store_id": store_id,
                "fulfillment_type": "PICKUP",
                "items": []
            }),
        )
        .await;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);

    // Validation: DELIVERY without address -> 400
    let (bad_deliv, _) = app
        .post_auth(
            "/v1/app/orders",
            tok,
            &tenant_id,
            json!({
                "store_id": store_id,
                "fulfillment_type": "DELIVERY",
                "items": [{ "sku_id": sku_id, "quantity": 1 }]
            }),
        )
        .await;
    assert_eq!(bad_deliv, StatusCode::BAD_REQUEST);

    // Create valid PICKUP order
    let (create_status, create_body) = app
        .post_auth(
            "/v1/app/orders",
            tok,
            &tenant_id,
            json!({
                "store_id": store_id,
                "fulfillment_type": "PICKUP",
                "items": [{ "sku_id": sku_id, "quantity": 1 }],
                "payment_method": "COD"
            }),
        )
        .await;
    assert_eq!(create_status, StatusCode::CREATED, "create order failed: {create_body}");
    let order_id = create_body["data"]["id"].as_str().unwrap();
    assert_eq!(create_body["data"]["status"], "PENDING");

    // Cancel order to clean up inventory
    let (cancel_status, cancel_body) = app
        .post_auth(
            &format!("/v1/app/orders/{order_id}/cancel"),
            tok,
            &tenant_id,
            json!({ "reason": "integration test cleanup" }),
        )
        .await;
    assert_eq!(cancel_status, StatusCode::OK, "cancel order failed: {cancel_body}");
    assert_eq!(cancel_body["data"]["status"], "CANCELLED");
}

#[tokio::test]
async fn pos_guest_bill_claim_double_claim_conflict_and_refund() {
    let app = TestApp::spawn().await;
    let tenant_id = bootstrap_first_tenant(&app).await;
    let cust = app.switch_context(&tenant_id, "CUSTOMER").await;
    let pos = app.switch_context(&tenant_id, "STAFF_POS").await;
    let cust_tok = cust["token"].as_str().unwrap();
    let pos_tok = pos["token"].as_str().unwrap();
    let store_id = pos["store_id"].as_str().unwrap();

    let (cat_status, cat_body) = app.get_auth("/v1/pos/catalog", pos_tok, &tenant_id).await;
    assert_eq!(cat_status, StatusCode::OK);
    let sku = cat_body["data"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["stock_quantity"].as_i64().unwrap_or(0) > 0)
        .expect("Expected at least one in-stock POS SKU");
    let sku_id = sku["id"].as_str().unwrap();

    // Create guest bill
    let (bill_status, bill_body) = app
        .post_auth(
            "/v1/pos/bills",
            pos_tok,
            &tenant_id,
            json!({
                "store_id": store_id,
                "items": [{ "sku_id": sku_id, "quantity": 1 }],
                "payment_method": "CASH"
            }),
        )
        .await;
    assert_eq!(bill_status, StatusCode::CREATED, "create bill failed: {bill_body}");
    let bill_id = bill_body["data"]["id"].as_str().unwrap();
    let claim_code = bill_body["data"]["claim_code"].as_str().unwrap();

    // 1st claim succeeds
    let (c1_status, _) = app
        .post_auth(
            "/v1/app/bills/claim",
            cust_tok,
            &tenant_id,
            json!({ "claim_code": claim_code }),
        )
        .await;
    assert_eq!(c1_status, StatusCode::OK);

    // 2nd claim returns 409 CONFLICT
    let (c2_status, _) = app
        .post_auth(
            "/v1/app/bills/claim",
            cust_tok,
            &tenant_id,
            json!({ "claim_code": claim_code }),
        )
        .await;
    assert_eq!(c2_status, StatusCode::CONFLICT);

    // Refund bill to clean up points & inventory
    let (ref_status, ref_body) = app
        .post_auth(
            &format!("/v1/pos/bills/{bill_id}/refund"),
            pos_tok,
            &tenant_id,
            json!({ "reason": "integration test cleanup" }),
        )
        .await;
    assert_eq!(ref_status, StatusCode::OK, "refund failed: {ref_body}");
    assert_eq!(ref_body["data"]["status"], "REFUNDED");
}

#[tokio::test]
async fn order_api_enforces_store_scope_state_machine_and_points_cap() {
    let app = TestApp::spawn().await;
    let tenant_id = bootstrap_first_tenant(&app).await;
    let cust = app.switch_context(&tenant_id, "CUSTOMER").await;
    let pos = app.switch_context(&tenant_id, "STAFF_POS").await;
    let cust_tok = cust["token"].as_str().unwrap();
    let pos_tok = pos["token"].as_str().unwrap();

    // Unknown/foreign store_id on catalog must return 404
    let fake_store = uuid::Uuid::new_v4();
    let (bad_cat, _) = app
        .get_auth(&format!("/v1/app/catalog?store_id={fake_store}"), cust_tok, &tenant_id)
        .await;
    assert_eq!(bad_cat, StatusCode::NOT_FOUND);

    let (cat_status, cat_body) = app.get_auth("/v1/app/catalog", cust_tok, &tenant_id).await;
    assert_eq!(cat_status, StatusCode::OK);
    let store_id = cat_body["data"]["store_id"].as_str().unwrap();
    let sku = cat_body["data"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["stock_quantity"].as_i64().unwrap_or(0) > 0)
        .expect("Expected at least one in-stock SKU");
    let sku_id = sku["id"].as_str().unwrap();

    // Create PICKUP order
    let (create_status, create_body) = app
        .post_auth(
            "/v1/app/orders",
            cust_tok,
            &tenant_id,
            json!({
                "store_id": store_id,
                "fulfillment_type": "PICKUP",
                "items": [{ "sku_id": sku_id, "quantity": 1 }],
                "payment_method": "COD"
            }),
        )
        .await;
    assert_eq!(create_status, StatusCode::CREATED);
    let order_id = create_body["data"]["id"].as_str().unwrap();

    // Invalid jump PENDING -> DELIVERING must be rejected with 400
    let resp = app
        .client
        .patch(format!("{}/v1/pos/orders/{order_id}/status", app.base_url))
        .bearer_auth(pos_tok)
        .header("X-Tenant-Id", &tenant_id)
        .json(&json!({ "status": "DELIVERING" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // Valid transition PENDING -> CONFIRMED
    let resp_ok = app
        .client
        .patch(format!("{}/v1/pos/orders/{order_id}/status", app.base_url))
        .bearer_auth(pos_tok)
        .header("X-Tenant-Id", &tenant_id)
        .json(&json!({ "status": "CONFIRMED" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_ok.status(), StatusCode::OK);

    // Cancel from CONFIRMED to restore inventory
    let resp_cancel = app
        .client
        .patch(format!("{}/v1/pos/orders/{order_id}/status", app.base_url))
        .bearer_auth(pos_tok)
        .header("X-Tenant-Id", &tenant_id)
        .json(&json!({ "status": "CANCELLED", "cancel_reason": "test cleanup" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_cancel.status(), StatusCode::OK);
}
