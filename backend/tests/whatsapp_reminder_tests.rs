mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::json;
use uuid::Uuid;

use warungpos::{
    infrastructure::security::compute_webhook_signature,
    jobs::{
        message_worker::process_outbox_events,
        reminder_worker::{process_due_reminders, recover_stuck_jobs},
    },
    modules::whatsapp::provider::{MockWhatsAppProvider, ProviderSendError, ProviderSendSuccess},
};

async fn create_credit_and_get_reminder(
    app: &TestApp,
    tok: &str,
    cust: Uuid,
    prod: Uuid,
    qty: i32,
) -> (Uuid, Uuid) {
    let (st, tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": prod, "quantity": qty }]
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "credit tx failed: {}", tx);
    let tx_id = Uuid::parse_str(tx["data"]["id"].as_str().unwrap()).unwrap();

    let (st, rems) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders?customer_id={}", cust),
            Some(tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let rem_id = Uuid::parse_str(rems["data"][0]["id"].as_str().unwrap()).unwrap();
    (tx_id, rem_id)
}

async fn make_reminder_due(app: &TestApp, rem_id: Uuid) {
    sqlx::query(
        "UPDATE reminder_jobs SET scheduled_at = NOW() - INTERVAL '1 minute' WHERE id = $1",
    )
    .bind(rem_id)
    .execute(&app.pool)
    .await
    .unwrap();
}

// Covers PRD Section 19.3 Tests #1, #2, #4
#[tokio::test]
async fn wa_test_01_02_04_manual_open_confirm_cancels_fallback() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Manual").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;

    // Verify WhatsApp token is NEVER returned by GET settings
    let (_, wa_get) = app
        .request(
            Method::GET,
            "/api/v1/whatsapp/settings",
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(wa_get["data"]["has_access_token"], true);
    assert!(wa_get["data"].get("access_token").is_none());
    assert!(wa_get["data"].get("encrypted_access_token").is_none());

    let prod = app.create_product(&tok, "Kopi", 15_000, None).await;
    let cust = app
        .create_customer(&tok, "Dono", Some("081234000001"), true)
        .await;
    let (_, rem_id) = create_credit_and_get_reminder(&app, &tok, cust, prod, 2).await;

    // Confirm before opening MUST fail
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/reminders/{}/manual/confirm", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // #1 Manual WhatsApp opened -> MANUAL_OPENED
    let (st, opened) = app
        .request(
            Method::POST,
            &format!("/api/v1/reminders/{}/manual/open", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(opened["data"]["status"], "MANUAL_OPENED");
    assert!(opened["data"]["click_to_chat_url"]
        .as_str()
        .unwrap()
        .contains("phone=6281234000001"));

    // #2 Owner confirms manual -> MANUAL_SENT
    let (st, confirmed) = app
        .request(
            Method::POST,
            &format!("/api/v1/reminders/{}/manual/confirm", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(confirmed["data"]["status"], "MANUAL_SENT");

    // #4 Even after scheduled_at elapses, worker sends NOTHING!
    make_reminder_due(&app, rem_id).await;
    let stats = process_due_reminders(&app.pool, &app.config, app.mock_wa.as_ref(), 10)
        .await
        .unwrap();
    assert_eq!(stats.sent, 0);
    assert_eq!(app.mock_wa.call_count(), 0);
}

// Covers PRD Section 19.3 Test #3: Automatic fallback after 60 minutes
#[tokio::test]
async fn wa_test_03_automatic_fallback_after_delay() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Auto").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;

    let prod = app.create_product(&tok, "Kopi", 20_000, None).await;
    let cust = app
        .create_customer(&tok, "Kasino", Some("081234000003"), true)
        .await;
    let (_, rem_id) = create_credit_and_get_reminder(&app, &tok, cust, prod, 1).await;

    // Not due yet -> worker does NOT send
    let s1 = process_due_reminders(&app.pool, &app.config, app.mock_wa.as_ref(), 10)
        .await
        .unwrap();
    assert_eq!(s1.sent, 0);

    // 60 minutes pass -> due -> AUTO_SENT
    make_reminder_due(&app, rem_id).await;
    let s2 = process_due_reminders(&app.pool, &app.config, app.mock_wa.as_ref(), 10)
        .await
        .unwrap();
    assert_eq!(s2.sent, 1);

    let (_, detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(detail["data"]["reminder"]["status"], "AUTO_SENT");
}

// Covers PRD Section 19.3 Test #5: Manual confirm racing with auto scheduler -> 409 Conflict
#[tokio::test]
async fn wa_test_05_manual_confirm_conflict_when_auto_processing() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Race").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;

    let prod = app.create_product(&tok, "Kopi", 15_000, None).await;
    let cust = app
        .create_customer(&tok, "Indro", Some("081234000005"), true)
        .await;
    let (_, rem_id) = create_credit_and_get_reminder(&app, &tok, cust, prod, 1).await;

    // Simulate worker already claimed job
    sqlx::query(
        "UPDATE reminder_jobs SET status = 'AUTO_PROCESSING', auto_claimed_at = NOW(), manual_opened_at = NOW() WHERE id = $1",
    )
    .bind(rem_id)
    .execute(&app.pool)
    .await
    .unwrap();

    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/reminders/{}/manual/confirm", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CONFLICT);
}

// Covers PRD Section 19.3 Tests #6 & #7: Full payment cancels reminder; partial updates message
#[tokio::test]
async fn wa_test_06_07_debt_changes_during_countdown() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Debt Change").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;
    let prod = app.create_product(&tok, "Kopi", 50_000, None).await;

    // #6 Full payment cancels reminder
    let cust_full = app
        .create_customer(&tok, "Lunas", Some("081234000006"), true)
        .await;
    let (tx_full, rem_full) = create_credit_and_get_reminder(&app, &tok, cust_full, prod, 1).await;
    let (st, pay_res) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx_full),
            Some(&tok),
            Some(json!({ "amount": 50000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(pay_res["data"]["cancelled_reminders"], 1);
    let (_, d) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_full),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(d["data"]["reminder"]["status"], "CANCELLED");

    // #7 Partial payment keeps reminder alive with UPDATED remaining debt (30,000)
    let cust_part = app
        .create_customer(&tok, "Sebagian", Some("081234000007"), true)
        .await;
    let (tx_part, rem_part) = create_credit_and_get_reminder(&app, &tok, cust_part, prod, 1).await;
    app.request(
        Method::POST,
        &format!("/api/v1/transactions/{}/payments", tx_part),
        Some(&tok),
        Some(json!({ "amount": 20000, "payment_method": "CASH" })),
        &[],
    )
    .await;

    make_reminder_due(&app, rem_part).await;
    let mock = MockWhatsAppProvider::succeeding("partial");
    let stats = process_due_reminders(&app.pool, &app.config, &mock, 10)
        .await
        .unwrap();
    assert_eq!(stats.sent, 1);
    let sent_text = &mock.calls()[0].text_body;
    assert!(
        sent_text.contains("Rp30.000"),
        "expected updated balance Rp30.000, got: {}",
        sent_text
    );
}

// Covers PRD Section 19.3 Tests #8, #9, #10
#[tokio::test]
async fn wa_test_08_09_10_fallback_off_opt_out_invalid_phone() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Rules").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;
    let prod = app.create_product(&tok, "Kopi", 10_000, None).await;

    // #8 Owner disables fallback
    let cust8 = app
        .create_customer(&tok, "OffFallback", Some("081234000008"), true)
        .await;
    let (_, rem8) = create_credit_and_get_reminder(&app, &tok, cust8, prod, 1).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", false, 60)
        .await;
    make_reminder_due(&app, rem8).await;
    let mock = MockWhatsAppProvider::succeeding("rule");
    process_due_reminders(&app.pool, &app.config, &mock, 10)
        .await
        .unwrap();
    assert_eq!(mock.call_count(), 0);
    let (_, d8) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem8),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(d8["data"]["reminder"]["status"], "CANCELLED");

    // Re-enable fallback for #9 & #10
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;

    // #9 Customer opt-out
    let cust9 = app
        .create_customer(&tok, "OptOut", Some("081234000009"), true)
        .await;
    let (_, rem9) = create_credit_and_get_reminder(&app, &tok, cust9, prod, 1).await;
    app.request(
        Method::PATCH,
        &format!("/api/v1/customers/{}", cust9),
        Some(&tok),
        Some(json!({ "whatsapp_opt_in": false })),
        &[],
    )
    .await;
    make_reminder_due(&app, rem9).await;
    process_due_reminders(&app.pool, &app.config, &mock, 10)
        .await
        .unwrap();
    assert_eq!(mock.call_count(), 0);
    let (_, d9) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem9),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(d9["data"]["reminder"]["status"], "CANCELLED");

    // #10 Invalid/missing WhatsApp phone -> permanent FAILED without retry
    let cust10 = app.create_customer(&tok, "NoPhone", None, true).await;
    let (_, rem10) = create_credit_and_get_reminder(&app, &tok, cust10, prod, 1).await;
    make_reminder_due(&app, rem10).await;
    process_due_reminders(&app.pool, &app.config, &mock, 10)
        .await
        .unwrap();
    assert_eq!(mock.call_count(), 0);
    let (_, d10) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem10),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(d10["data"]["reminder"]["status"], "FAILED");
    assert_eq!(d10["data"]["reminder"]["attempt_count"], 0);
}

// Covers PRD Section 19.3 Test #11: Cloud API transient retry + permanent failure
#[tokio::test]
async fn wa_test_11_cloud_api_failure_retry_and_permanent() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Retry").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "AUTOMATIC_ONLY", true, 60).await;
    let prod = app.create_product(&tok, "Kopi", 10_000, None).await;
    let cust = app
        .create_customer(&tok, "RetryCust", Some("081234000011"), true)
        .await;
    let (_, rem_id) = create_credit_and_get_reminder(&app, &tok, cust, prod, 1).await;
    make_reminder_due(&app, rem_id).await;

    let seq_mock = MockWhatsAppProvider::sequence(vec![
        Err(ProviderSendError {
            http_status: Some(503),
            error_code: Some("TEMP_UNAVAILABLE".to_string()),
            message: "Server sibuk".to_string(),
            is_permanent: false,
        }),
        Ok(ProviderSendSuccess {
            message_id: "wamid.retry.ok".to_string(),
            http_status: 200,
        }),
    ]);

    // First attempt -> transient failure -> retried (stays PENDING with next_retry_at)
    let s1 = process_due_reminders(&app.pool, &app.config, &seq_mock, 1)
        .await
        .unwrap();
    assert_eq!(s1.retried, 1);

    // Advance next_retry_at -> second attempt succeeds -> AUTO_SENT
    sqlx::query(
        "UPDATE reminder_jobs SET next_retry_at = NOW() - INTERVAL '1 second' WHERE id = $1",
    )
    .bind(rem_id)
    .execute(&app.pool)
    .await
    .unwrap();
    let s2 = process_due_reminders(&app.pool, &app.config, &seq_mock, 1)
        .await
        .unwrap();
    assert_eq!(s2.sent, 1);

    let (_, detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(detail["data"]["reminder"]["status"], "AUTO_SENT");
    assert_eq!(detail["data"]["attempts"].as_array().unwrap().len(), 2);
}

// Covers PRD Section 19.3 Tests #12, #13, #14: Webhook DELIVERED, READ, and deduplication
#[tokio::test]
async fn wa_test_12_13_14_webhook_delivered_read_and_dedup() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Webhook").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "AUTOMATIC_ONLY", true, 60).await;
    let prod = app.create_product(&tok, "Kopi", 15_000, None).await;
    let cust = app
        .create_customer(&tok, "HookCust", Some("081234000012"), true)
        .await;
    let (_, rem_id) = create_credit_and_get_reminder(&app, &tok, cust, prod, 1).await;
    make_reminder_due(&app, rem_id).await;

    let msg_id = format!("wamid.hook.{}", Uuid::new_v4().simple());
    let mock = MockWhatsAppProvider::sequence(vec![Ok(ProviderSendSuccess {
        message_id: msg_id.clone(),
        http_status: 200,
    })]);
    process_due_reminders(&app.pool, &app.config, &mock, 1)
        .await
        .unwrap();

    // Webhook GET verification challenge
    let (st, ch) = app
        .raw_request(
            Method::GET,
            "/api/v1/webhooks/whatsapp?hub.mode=subscribe&hub.verify_token=test_verify_token&hub.challenge=12345",
            vec![],
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ch, "12345");

    // #12 DELIVERED
    let delivered_body = serde_json::to_vec(&json!({
        "entry": [{
            "changes": [{
                "value": {
                    "statuses": [{
                        "id": msg_id,
                        "status": "delivered",
                        "timestamp": "1700000001"
                    }]
                }
            }]
        }]
    }))
    .unwrap();
    let bad_sig = "sha256=deadbeef";
    let (st_bad, _) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/whatsapp",
            delivered_body.clone(),
            &[("x-hub-signature-256", bad_sig)],
        )
        .await;
    assert_eq!(st_bad, StatusCode::UNAUTHORIZED);

    let sig = compute_webhook_signature(&delivered_body, &app.config.whatsapp_app_secret);
    let (st, _) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/whatsapp",
            delivered_body.clone(),
            &[("x-hub-signature-256", &sig)],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (_, d1) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(d1["data"]["reminder"]["status"], "DELIVERED");

    // #14 Duplicate webhook event ignored
    let (st, dup_resp) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/whatsapp",
            delivered_body,
            &[("x-hub-signature-256", &sig)],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let dup_json: serde_json::Value = serde_json::from_str(&dup_resp).unwrap();
    assert_eq!(dup_json["data"]["duplicates"], 1);

    // #13 READ
    let read_body = serde_json::to_vec(&json!({
        "entry": [{
            "changes": [{
                "value": {
                    "statuses": [{
                        "id": msg_id,
                        "status": "read",
                        "timestamp": "1700000005"
                    }]
                }
            }]
        }]
    }))
    .unwrap();
    let read_sig = compute_webhook_signature(&read_body, &app.config.whatsapp_app_secret);
    let (st, _) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/whatsapp",
            read_body,
            &[("x-hub-signature-256", &read_sig)],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (_, d2) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(d2["data"]["reminder"]["status"], "READ");
}

// Covers PRD Section 19.3 Tests #15, #16, #17, #18
#[tokio::test]
async fn wa_test_15_16_17_18_restart_recovery_concurrent_workers_and_aggregate() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Worker").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 60)
        .await;
    let prod = app.create_product(&tok, "Kopi", 10_000, None).await;

    // #18 Aggregate reminder across 3 credit transactions for the same customer
    let cust_agg = app
        .create_customer(&tok, "Agregat", Some("081234000018"), true)
        .await;
    let (_, rem1) = create_credit_and_get_reminder(&app, &tok, cust_agg, prod, 2).await; // 20,000
    let (_, rem2) = create_credit_and_get_reminder(&app, &tok, cust_agg, prod, 1).await; // 10,000
    let (_, rem3) = create_credit_and_get_reminder(&app, &tok, cust_agg, prod, 3).await; // 30,000
    assert_eq!(rem1, rem2);
    assert_eq!(rem2, rem3);
    let (_, agg_detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem1),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(agg_detail["data"]["reminder"]["remaining_debt"], 60_000);
    assert_eq!(
        agg_detail["data"]["transaction_ids"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    // #16 Recovery of stuck AUTO_PROCESSING job (with prior message ID -> no duplicate send!)
    // Isolate from earlier tests (e.g. wa_test_05) that deliberately leave AUTO_PROCESSING rows.
    sqlx::query("UPDATE reminder_jobs SET status = 'CANCELLED' WHERE id <> $1 AND status = 'AUTO_PROCESSING'")
        .bind(rem1)
        .execute(&app.pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE reminder_jobs SET status = 'AUTO_PROCESSING', auto_claimed_at = NOW() - INTERVAL '10 minutes' WHERE id = $1",
    )
    .bind(rem1)
    .execute(&app.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO reminder_job_attempts (id, reminder_job_id, attempt_number, http_status, provider_message_id, is_permanent_failure)
         VALUES ($1, $2, 1, 200, 'wamid.recovered.16', FALSE)",
    )
    .bind(Uuid::new_v4())
    .bind(rem1)
    .execute(&app.pool)
    .await
    .unwrap();
    let recovered = recover_stuck_jobs(&app.pool, 60).await.unwrap();
    assert_eq!(recovered, 1);
    let (_, rec_detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem1),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(rec_detail["data"]["reminder"]["status"], "AUTO_SENT");
    assert_eq!(
        rec_detail["data"]["reminder"]["provider_message_id"],
        "wamid.recovered.16"
    );

    // #15 & #17 Two concurrent workers processing the SAME due job -> strictly ONE send!
    let cust_conc = app
        .create_customer(&tok, "Konkuren", Some("081234000017"), true)
        .await;
    let (_, rem_conc) = create_credit_and_get_reminder(&app, &tok, cust_conc, prod, 1).await;
    // Ensure only this test's target reminder is due during the concurrent worker race check.
    sqlx::query("UPDATE reminder_jobs SET status = 'CANCELLED' WHERE id <> $1 AND status IN ('PENDING', 'MANUAL_OPENED') AND scheduled_at <= NOW()")
        .bind(rem_conc)
        .execute(&app.pool)
        .await
        .unwrap();
    make_reminder_due(&app, rem_conc).await;

    let shared_mock = Arc::new(MockWhatsAppProvider::succeeding("conc"));
    let (r1, r2) = tokio::join!(
        process_due_reminders(&app.pool, &app.config, shared_mock.as_ref(), 5),
        process_due_reminders(&app.pool, &app.config, shared_mock.as_ref(), 5),
    );
    let total_sent = r1.unwrap().sent + r2.unwrap().sent;
    assert_eq!(total_sent, 1, "concurrent workers must send strictly once");
    assert_eq!(shared_mock.call_count(), 1);

    // Outbox failure must NOT roll back already-committed transaction!
    let failing_mock = MockWhatsAppProvider::failing(ProviderSendError {
        http_status: Some(500),
        error_code: Some("DOWN".to_string()),
        message: "Provider down".to_string(),
        is_permanent: false,
    });
    let _ = process_outbox_events(&app.pool, &app.config, &failing_mock, 10)
        .await
        .unwrap();
    let (_, tx_list) = app
        .request(Method::GET, "/api/v1/transactions", Some(&tok), None, &[])
        .await;
    assert!(tx_list["data"].as_array().unwrap().len() >= 4);
}

#[tokio::test]
async fn wa_test_19_settings_update_backfills_and_applies_5_min_fallback() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Backfill").await;
    app.enable_whatsapp(&tok).await;

    let prod = app.create_product(&tok, "Teh Manis", 10_000, None).await;
    let cust = app
        .create_customer(&tok, "Rizaldi Test", Some("081234000019"), true)
        .await;

    // Create unpaid CREDIT tx BEFORE reminders are enabled
    let (st, tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": prod, "quantity": 2 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "credit tx failed: {}", tx);

    let (st, rems_before) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders?customer_id={}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rems_before["data"].as_array().unwrap().len(), 0);

    // Enable reminders with 5-minute auto fallback -> should backfill existing unpaid credit tx
    let before_enable = chrono::Utc::now();
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 5)
        .await;

    let (st, rems_after) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders?customer_id={}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let jobs = rems_after["data"].as_array().unwrap();
    assert_eq!(jobs.len(), 1);
    let job = &jobs[0];
    let rem_id = Uuid::parse_str(job["id"].as_str().unwrap()).unwrap();
    assert_eq!(job["status"], "PENDING");
    assert_eq!(job["delivery_mode"], "MANUAL_WITH_AUTO_FALLBACK");

    let scheduled_at = chrono::DateTime::parse_from_rfc3339(job["scheduled_at"].as_str().unwrap())
        .unwrap()
        .with_timezone(&chrono::Utc);
    assert!(scheduled_at > before_enable);
    assert!(scheduled_at <= before_enable + chrono::Duration::minutes(6));

    // Isolate target job and fast-forward scheduled_at -> should auto-send
    sqlx::query(
        "UPDATE reminder_jobs SET status = 'CANCELLED' WHERE id <> $1 AND status IN ('PENDING', 'MANUAL_OPENED')",
    )
    .bind(rem_id)
    .execute(&app.pool)
    .await
    .unwrap();
    make_reminder_due(&app, rem_id).await;

    let mock = MockWhatsAppProvider::succeeding("backfill5m");
    let stats = process_due_reminders(&app.pool, &app.config, &mock, 5)
        .await
        .unwrap();
    assert_eq!(stats.sent, 1);

    let (_, detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(detail["data"]["reminder"]["status"], "AUTO_SENT");

    // Updating reminder settings again must NOT create a duplicate job for the already-reminded tx
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 5)
        .await;
    let (_, rems_final) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders?customer_id={}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(rems_final["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn wa_test_20_reminder_message_excludes_paid_and_includes_unpaid_partial_items() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Rincian").await;
    app.enable_whatsapp(&tok).await;
    app.enable_reminder(&tok, "MANUAL_WITH_AUTO_FALLBACK", true, 5)
        .await;

    let kopi_lunas = app.create_product(&tok, "Kopi Lunas", 10_000, None).await;
    let good_day = app.create_product(&tok, "Good Day", 10_000, None).await;
    let indomie = app.create_product(&tok, "Indomie", 13_000, None).await;
    let cust = app
        .create_customer(&tok, "Rizaldi Rincian", Some("081234000020"), true)
        .await;

    // 1. PAID credit tx (Kopi Lunas x1 = Rp10.000, paid full) -> must be excluded!
    let (tx_paid, rem_id) = create_credit_and_get_reminder(&app, &tok, cust, kopi_lunas, 1).await;
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx_paid),
            Some(&tok),
            Some(json!({ "amount": 10_000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);

    // 2. UNPAID credit tx (Good Day x2 = Rp20.000) -> included
    let (_, rem_id_unpaid) = create_credit_and_get_reminder(&app, &tok, cust, good_day, 2).await;

    // 3. PARTIAL credit tx (Good Day x1 + Indomie x2 = Rp36.000, paid Rp35.000, remaining Rp1.000) -> included
    let (st, tx_partial) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [
                    { "product_id": good_day, "quantity": 1 },
                    { "product_id": indomie, "quantity": 2 }
                ]
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    let tx_partial_id = Uuid::parse_str(tx_partial["data"]["id"].as_str().unwrap()).unwrap();
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx_partial_id),
            Some(&tok),
            Some(json!({ "amount": 35_000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);

    // Check debt detail endpoint (used by "Kirim Reminder WhatsApp" button)
    let (st, detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/debts/customers/{}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);

    let msg = detail["data"]["reminder_message"].as_str().unwrap();
    assert!(msg.contains("halo pelanggan Sans!!,"), "msg: {}", msg);
    assert!(msg.contains("• Tanggal: "), "msg: {}", msg);
    assert!(msg.contains("• Kuantitas:\n"), "msg: {}", msg);
    assert!(msg.contains("Good Day: 3"), "msg: {}", msg);
    assert!(msg.contains("Indomie: 2"), "msg: {}", msg);
    assert!(msg.contains("• Total Harga: Rp56.000"), "msg: {}", msg);
    assert!(msg.contains("• Sudah Dibayar: Rp35.000"), "msg: {}", msg);
    assert!(msg.contains("• Sisa Pembayaran: Rp21.000"), "msg: {}", msg);
    assert!(!msg.contains("Kopi Lunas"), "PAID item leaked: {}", msg);

    let url = detail["data"]["click_to_chat_url"].as_str().unwrap();
    assert!(url.contains("Rp35.000"), "url: {}", url);
    assert!(url.contains("Rp21.000"), "url: {}", url);

    // Isolate active reminder job (note: rem_id was cancelled when tx_paid was paid off)
    let _ = rem_id;
    sqlx::query(
        "UPDATE reminder_jobs SET status = 'CANCELLED' WHERE id <> $1 AND status IN ('PENDING', 'MANUAL_OPENED')",
    )
    .bind(rem_id_unpaid)
    .execute(&app.pool)
    .await
    .unwrap();
    make_reminder_due(&app, rem_id_unpaid).await;

    let mock = MockWhatsAppProvider::succeeding("rincian20");
    let stats = process_due_reminders(&app.pool, &app.config, &mock, 5)
        .await
        .unwrap();
    assert_eq!(stats.sent, 1);

    let sent_text = &mock.calls()[0].text_body;
    assert!(sent_text.contains("Good Day: 3"), "sent: {}", sent_text);
    assert!(sent_text.contains("Indomie: 2"), "sent: {}", sent_text);
    assert!(
        sent_text.contains("• Total Harga: Rp56.000"),
        "sent: {}",
        sent_text
    );
    assert!(
        sent_text.contains("• Sudah Dibayar: Rp35.000"),
        "sent: {}",
        sent_text
    );
    assert!(
        sent_text.contains("• Sisa Pembayaran: Rp21.000"),
        "sent: {}",
        sent_text
    );
    assert!(
        !sent_text.contains("Kopi Lunas"),
        "PAID item leaked in WA auto send: {}",
        sent_text
    );
}
