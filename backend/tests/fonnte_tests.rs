use axum::http::{Method, StatusCode};
use serde_json::json;
use uuid::Uuid;
use wiremock::{
    matchers::{body_json, header, method, path},
    Mock, MockServer, ResponseTemplate,
};

use warungpos::{
    jobs::reminder_worker::process_due_reminders,
    modules::whatsapp::provider::{
        FonnteProvider, MockBehavior, ProviderSendRequest, ProviderSendSuccess, WhatsAppProvider,
    },
};

mod common;
use common::TestApp;

#[tokio::test]
async fn fonnte_provider_sends_raw_auth_header_and_parses_response() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/send"))
        .and(header("authorization", "my_fonnte_device_token"))
        .and(body_json(json!({
            "target": "6281234567890",
            "message": "Halo Fonnte",
            "countryCode": "62"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": true,
            "reason": "success",
            "process": "success",
            "id": ["fonnte_msg_001"],
            "target": ["6281234567890"]
        })))
        .mount(&server)
        .await;

    let provider = FonnteProvider::new(server.uri());
    let ok = provider
        .send_message(ProviderSendRequest {
            provider_type: "FONNTE".to_string(),
            phone_number_id: String::new(),
            access_token: "my_fonnte_device_token".to_string(),
            recipient_phone: "+6281234567890".to_string(),
            template_name: None,
            template_params: vec![],
            text_body: "Halo Fonnte".to_string(),
        })
        .await
        .expect("fonnte send should succeed");
    assert_eq!(ok.message_id, "fonnte_msg_001");
    assert_eq!(ok.http_status, 200);

    // Rejected invalid token should be permanent failure
    let err_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/send"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": false,
            "reason": "invalid token"
        })))
        .mount(&err_server)
        .await;
    let err_provider = FonnteProvider::new(err_server.uri());
    let err = err_provider
        .send_message(ProviderSendRequest {
            provider_type: "FONNTE".to_string(),
            phone_number_id: String::new(),
            access_token: "bad_token".to_string(),
            recipient_phone: "+6281234567890".to_string(),
            template_name: None,
            template_params: vec![],
            text_body: "Test".to_string(),
        })
        .await
        .expect_err("invalid token should fail");
    assert!(err.is_permanent);

    // Real-world Fonnte response: integer array id + detail field
    let int_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/send"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "detail": "success! message in queue",
            "id": [123456789],
            "process": "pending",
            "status": true,
            "target": ["6281234567890"]
        })))
        .mount(&int_server)
        .await;
    let int_res = FonnteProvider::new(int_server.uri())
        .send_message(ProviderSendRequest {
            provider_type: "FONNTE".to_string(),
            phone_number_id: String::new(),
            access_token: "tok".to_string(),
            recipient_phone: "+6281234567890".to_string(),
            template_name: None,
            template_params: vec![],
            text_body: "Test int id".to_string(),
        })
        .await
        .expect("integer array id should succeed");
    assert_eq!(int_res.message_id, "123456789");

    // Null id with status: true should succeed with generated fallback id
    let null_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/send"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": true,
            "id": null
        })))
        .mount(&null_server)
        .await;
    let null_res = FonnteProvider::new(null_server.uri())
        .send_message(ProviderSendRequest {
            provider_type: "FONNTE".to_string(),
            phone_number_id: String::new(),
            access_token: "tok".to_string(),
            recipient_phone: "+6281234567890".to_string(),
            template_name: None,
            template_params: vec![],
            text_body: "Test null id".to_string(),
        })
        .await
        .expect("null id should succeed");
    assert!(null_res.message_id.starts_with("fonnte."));

    // Scalar string id with status: true should succeed
    let scalar_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/send"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": true,
            "id": "abc123"
        })))
        .mount(&scalar_server)
        .await;
    let scalar_res = FonnteProvider::new(scalar_server.uri())
        .send_message(ProviderSendRequest {
            provider_type: "FONNTE".to_string(),
            phone_number_id: String::new(),
            access_token: "tok".to_string(),
            recipient_phone: "+6281234567890".to_string(),
            template_name: None,
            template_params: vec![],
            text_body: "Test scalar id".to_string(),
        })
        .await
        .expect("scalar string id should succeed");
    assert_eq!(scalar_res.message_id, "abc123");
}

#[tokio::test]
async fn fonnte_settings_without_phone_id_and_webhook_status_flow() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Fonnte").await;

    // Save Fonnte settings with ONLY access_token (no phone_number_id required!)
    let (st, wa_res) = app
        .request(
            Method::PUT,
            "/api/v1/whatsapp/settings",
            Some(&tok),
            Some(json!({
                "provider": "FONNTE",
                "is_enabled": true,
                "access_token": "fonnte_secret_device_token",
                "notify_on_transaction": true,
                "notify_on_payment": true
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK, "fonnte settings failed: {}", wa_res);
    assert_eq!(wa_res["data"]["provider"], "FONNTE");
    assert_eq!(wa_res["data"]["has_access_token"], true);
    assert_eq!(wa_res["data"]["connection_status"], "CONNECTED");
    assert!(wa_res["data"].get("access_token").is_none());

    app.enable_reminder(&tok, "AUTOMATIC_ONLY", true, 60).await;
    let prod = app.create_product(&tok, "Kopi", 15_000, None).await;
    let cust = app
        .create_customer(&tok, "FonnteCust", Some("081234999888"), true)
        .await;

    let (st, _) = app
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
    assert_eq!(st, StatusCode::CREATED);

    let (_, rems) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders?customer_id={}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    let rem_id = Uuid::parse_str(rems["data"][0]["id"].as_str().unwrap()).unwrap();
    sqlx::query(
        "UPDATE reminder_jobs SET scheduled_at = NOW() - INTERVAL '1 minute' WHERE id = $1",
    )
    .bind(rem_id)
    .execute(&app.pool)
    .await
    .unwrap();

    // Isolate this reminder and trigger worker
    sqlx::query("UPDATE reminder_jobs SET status = 'CANCELLED' WHERE id <> $1 AND status IN ('PENDING', 'MANUAL_OPENED')")
        .bind(rem_id)
        .execute(&app.pool)
        .await
        .unwrap();
    // Use a unique provider_message_id so parallel/repeated test runs never collide.
    let expected_msg_id = format!("fonnte.test.{}", Uuid::new_v4().simple());
    app.mock_wa
        .set_behavior(MockBehavior::Sequence(vec![Ok(ProviderSendSuccess {
            message_id: expected_msg_id.clone(),
            http_status: 200,
        })]));

    let stats = process_due_reminders(&app.pool, &app.config, app.mock_wa.as_ref(), 5)
        .await
        .unwrap();
    assert_eq!(stats.sent, 1);
    assert_eq!(app.mock_wa.calls()[0].provider_type, "FONNTE");

    let (_, detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    let msg_id = detail["data"]["reminder"]["provider_message_id"]
        .as_str()
        .unwrap()
        .to_string();

    // Reject invalid webhook token
    let body = serde_json::to_vec(&json!({
        "device": "628111111111",
        "id": msg_id,
        "stateid": "s1",
        "status": "delivered",
        "state": "delivered"
    }))
    .unwrap();
    let (st_bad, _) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/fonnte?token=wrong_token",
            body.clone(),
            &[("content-type", "application/json")],
        )
        .await;
    assert_eq!(st_bad, StatusCode::UNAUTHORIZED);

    // Valid token updates to DELIVERED
    let (st_ok, _) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/fonnte?token=test_fonnte_webhook_token",
            body.clone(),
            &[("content-type", "application/json")],
        )
        .await;
    assert_eq!(st_ok, StatusCode::OK);

    // Duplicate event ignored
    let (st_dup, dup_raw) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/fonnte?token=test_fonnte_webhook_token",
            body,
            &[("content-type", "application/json")],
        )
        .await;
    assert_eq!(st_dup, StatusCode::OK);
    let dup_json: serde_json::Value = serde_json::from_str(&dup_raw).unwrap();
    assert_eq!(dup_json["data"]["duplicates"], 1);

    // READ event upgrades status monotonically
    let read_body = serde_json::to_vec(&json!({
        "device": "628111111111",
        "id": msg_id,
        "stateid": "s2",
        "status": "read",
        "state": "read"
    }))
    .unwrap();
    let (st_read, _) = app
        .raw_request(
            Method::POST,
            "/api/v1/webhooks/fonnte?token=test_fonnte_webhook_token",
            read_body,
            &[("content-type", "application/json")],
        )
        .await;
    assert_eq!(st_read, StatusCode::OK);

    let (_, after) = app
        .request(
            Method::GET,
            &format!("/api/v1/reminders/{}", rem_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(after["data"]["reminder"]["status"], "READ");
}
