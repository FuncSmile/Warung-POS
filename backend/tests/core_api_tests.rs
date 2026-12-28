mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::TestApp;
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn auth_full_flow_and_refresh_rotation() {
    let app = TestApp::new().await;
    let email = format!("auth_{}@warung.test", Uuid::new_v4().simple());

    // Register
    let (status, reg) = app
        .request(
            Method::POST,
            "/api/v1/auth/register",
            None,
            Some(json!({
                "name": "Budi",
                "shop_name": "Warkop Budi",
                "email": email,
                "password": "Password123"
            })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let access1 = reg["data"]["tokens"]["access_token"]
        .as_str()
        .unwrap()
        .to_string();
    let refresh1 = reg["data"]["tokens"]["refresh_token"]
        .as_str()
        .unwrap()
        .to_string();

    // Duplicate email rejected
    let (status, _) = app
        .request(
            Method::POST,
            "/api/v1/auth/register",
            None,
            Some(json!({
                "name": "Budi 2",
                "shop_name": "Warkop 2",
                "email": email,
                "password": "Password123"
            })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Get profile
    let (status, me) = app
        .request(Method::GET, "/api/v1/auth/me", Some(&access1), None, &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["data"]["shop"]["name"], "Warkop Budi");
    assert_eq!(me["data"]["shop"]["timezone"], "Asia/Jakarta");

    // Refresh token rotation
    let (status, ref_res) = app
        .request(
            Method::POST,
            "/api/v1/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh1 })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let refresh2 = ref_res["data"]["refresh_token"]
        .as_str()
        .unwrap()
        .to_string();

    // Old refresh token is revoked and must fail!
    let (status, _) = app
        .request(
            Method::POST,
            "/api/v1/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh1 })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Logout revokes new refresh token
    let (status, _) = app
        .request(
            Method::POST,
            "/api/v1/auth/logout",
            Some(&access1),
            Some(json!({ "refresh_token": refresh2 })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = app
        .request(
            Method::POST,
            "/api/v1/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh2 })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Change password & verify login with new password
    let (status, _) = app
        .request(
            Method::PUT,
            "/api/v1/auth/password",
            Some(&access1),
            Some(json!({
                "current_password": "Password123",
                "new_password": "NewPassword456"
            })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = app
        .request(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({ "email": email, "password": "Password123" })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = app
        .request(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({ "email": email, "password": "NewPassword456" })),
            &[],
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn products_customers_and_tenant_isolation() {
    let app = TestApp::new().await;
    let (_, tok_a, _) = app.register_owner("Warkop A").await;
    let (_, tok_b, _) = app.register_owner("Warkop B").await;

    // Owner A creates category & product
    let (st, cat) = app
        .request(
            Method::POST,
            "/api/v1/categories",
            Some(&tok_a),
            Some(json!({ "name": "Kopi" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    let cat_id = cat["data"]["id"].as_str().unwrap();

    let (st, prod) = app
        .request(
            Method::POST,
            "/api/v1/products",
            Some(&tok_a),
            Some(json!({
                "name": "Kopi Susu",
                "category_id": cat_id,
                "selling_price": 12000,
                "cost_price": 7000,
                "stock": null
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    let prod_id = prod["data"]["id"].as_str().unwrap();

    // Owner A creates customer with local Indonesian phone -> normalized to +62
    let (st, cust) = app
        .request(
            Method::POST,
            "/api/v1/customers",
            Some(&tok_a),
            Some(json!({
                "name": "Andi",
                "phone": "081234567890",
                "whatsapp_phone": "081234567890",
                "whatsapp_opt_in": true,
                "whatsapp_opt_in_source": "IN_STORE"
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(cust["data"]["whatsapp_phone"], "+6281234567890");
    let cust_id = cust["data"]["id"].as_str().unwrap();

    // Tenant B MUST NOT access Owner A's product or customer
    let (st, _) = app
        .request(
            Method::GET,
            &format!("/api/v1/products/{}", prod_id),
            Some(&tok_b),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = app
        .request(
            Method::GET,
            &format!("/api/v1/customers/{}", cust_id),
            Some(&tok_b),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = app
        .request(
            Method::DELETE,
            &format!("/api/v1/products/{}", prod_id),
            Some(&tok_b),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // Owner A archives product -> cannot be added to new transactions
    let (st, archived) = app
        .request(
            Method::DELETE,
            &format!("/api/v1/products/{}", prod_id),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(archived["data"]["is_active"], false);

    let (st, _) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok_a),
            Some(json!({
                "transaction_type": "CASH",
                "items": [{ "product_id": prod_id, "quantity": 1 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // Tenant B cannot delete Tenant A's customer
    let (st, _) = app
        .request(
            Method::DELETE,
            &format!("/api/v1/customers/{}", cust_id),
            Some(&tok_b),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // 1. Unreferenced customer is permanently deleted
    let (st, del_res) = app
        .request(
            Method::DELETE,
            &format!("/api/v1/customers/{}", cust_id),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(del_res["data"]["deleted"], true);
    assert_eq!(del_res["data"]["archived"], false);

    let (st, _) = app
        .request(
            Method::GET,
            &format!("/api/v1/customers/{}", cust_id),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // 2. Customer with active unpaid debt -> 409 Conflict
    let prod2 = app.create_product(&tok_a, "Teh Tarik", 10_000, None).await;
    let cust_debt = app
        .create_customer(&tok_a, "Budi Utang", Some("081555666777"), false)
        .await;
    let (st, debt_tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok_a),
            Some(json!({
                "customer_id": cust_debt,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": prod2, "quantity": 1 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    let debt_tx_id = debt_tx["data"]["id"].as_str().unwrap().to_string();

    let (st, _) = app
        .request(
            Method::DELETE,
            &format!("/api/v1/customers/{}", cust_debt),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // 3. After debt is paid off, delete safe-archives customer while keeping transaction history
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", debt_tx_id),
            Some(&tok_a),
            Some(json!({ "amount": 10000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);

    let (st, arch_res) = app
        .request(
            Method::DELETE,
            &format!("/api/v1/customers/{}", cust_debt),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(arch_res["data"]["deleted"], false);
    assert_eq!(arch_res["data"]["archived"], true);

    let (_, cust_after) = app
        .request(
            Method::GET,
            &format!("/api/v1/customers/{}", cust_debt),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(cust_after["data"]["is_active"], false);
    let (st, hist) = app
        .request(
            Method::GET,
            &format!("/api/v1/customers/{}/transactions", cust_debt),
            Some(&tok_a),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(hist["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn financial_core_cash_credit_payments_void_idempotency() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Finansial").await;
    let (_, other_tok, _) = app.register_owner("Warkop Lain").await;

    let kopi = app
        .create_product(&tok, "Kopi Tubruk", 10_000, Some(10))
        .await;
    let roti = app.create_product(&tok, "Roti Bakar", 15_000, None).await;
    let cust = app
        .create_customer(&tok, "Siti", Some("081111222333"), true)
        .await;

    // 1. Cash transaction with Idempotency-Key
    let idem_key = Uuid::new_v4().to_string();
    let cash_payload = json!({
        "transaction_type": "CASH",
        "items": [
            { "product_id": kopi, "quantity": 2 },
            { "product_id": roti, "quantity": 1 }
        ],
        "initial_payment": 50000,
        "payment_method": "CASH"
    });
    let (st1, tx1) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(cash_payload.clone()),
            &[("idempotency-key", &idem_key)],
        )
        .await;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(tx1["data"]["total_amount"], 35_000);
    assert_eq!(tx1["data"]["total_paid"], 35_000);
    assert_eq!(tx1["data"]["change_amount"], 15_000);
    assert_eq!(tx1["data"]["payment_status"], "PAID");
    let tx1_id = tx1["data"]["id"].as_str().unwrap().to_string();

    // Replay same Idempotency-Key returns same transaction ID without double stock deduction
    let (st2, tx1_replay) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(cash_payload),
            &[("idempotency-key", &idem_key)],
        )
        .await;
    assert_eq!(st2, StatusCode::CREATED);
    assert_eq!(tx1_replay["data"]["id"], tx1_id);

    // Same Idempotency-Key with DIFFERENT payload returns 409 Conflict
    let (st_conflict, _) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "transaction_type": "CASH",
                "items": [{ "product_id": kopi, "quantity": 1 }]
            })),
            &[("idempotency-key", &idem_key)],
        )
        .await;
    assert_eq!(st_conflict, StatusCode::CONFLICT);

    // Verify stock decremented by 2 (10 -> 8), NOT 4
    let (_, p_after) = app
        .request(
            Method::GET,
            &format!("/api/v1/products/{}", kopi),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(p_after["data"]["stock"], 8);

    // 2. Credit transaction with partial initial payment (50,000 total, 20,000 initial -> 30,000 remaining)
    let (st, tx2) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": kopi, "quantity": 5 }],
                "initial_payment": 20000,
                "payment_method": "CASH"
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(tx2["data"]["total_amount"], 50_000);
    assert_eq!(tx2["data"]["total_paid"], 20_000);
    assert_eq!(tx2["data"]["remaining_debt"], 30_000);
    assert_eq!(tx2["data"]["payment_status"], "PARTIAL");
    let tx2_id = tx2["data"]["id"].as_str().unwrap().to_string();

    // Verify snapshot preserved even after product price changes!
    app.request(
        Method::PATCH,
        &format!("/api/v1/products/{}", kopi),
        Some(&tok),
        Some(json!({ "selling_price": 25000 })),
        &[],
    )
    .await;
    let (_, tx2_detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/transactions/{}", tx2_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(tx2_detail["data"]["items"][0]["unit_price"], 10_000);

    // 3. Overpayment rejected
    let (st_over, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx2_id),
            Some(&tok),
            Some(json!({ "amount": 30001, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st_over, StatusCode::UNPROCESSABLE_ENTITY);

    // 4. Tenant B cannot pay or view Tenant A's transaction
    let (st_iso, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx2_id),
            Some(&other_tok),
            Some(json!({ "amount": 10000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st_iso, StatusCode::NOT_FOUND);

    // 5. Partial payment 10,000 -> remaining 20,000, status PARTIAL
    let (st, pay1) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx2_id),
            Some(&tok),
            Some(json!({ "amount": 10000, "payment_method": "BANK_TRANSFER" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(pay1["data"]["remaining_debt"], 20_000);
    assert_eq!(pay1["data"]["payment_status"], "PARTIAL");

    // 6. Multi-transaction debt aggregation
    let (st, tx3) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": roti, "quantity": 2 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(tx3["data"]["remaining_debt"], 30_000);
    assert_eq!(tx3["data"]["payment_status"], "UNPAID");

    let (st, debt_detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/debts/customers/{}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(debt_detail["data"]["remaining_debt"], 50_000);
    let debt_txs = debt_detail["data"]["transactions"].as_array().unwrap();
    assert_eq!(debt_txs.len(), 2);
    let tx2_debt = debt_txs
        .iter()
        .find(|t| t["id"].as_str() == Some(tx2_id.as_str()))
        .expect("transaksi utang pertama harus ada di detail utang");
    let tx2_items = tx2_debt["items"].as_array().unwrap();
    assert_eq!(tx2_items.len(), 1);
    assert_eq!(tx2_items[0]["product_name"], "Kopi Tubruk");
    assert_eq!(tx2_items[0]["quantity"], 5);
    assert_eq!(tx2_items[0]["unit_price"], 10_000);
    assert_eq!(tx2_items[0]["subtotal"], 50_000);
    let tx3_id = tx3["data"]["id"].as_str().unwrap();
    let tx3_debt = debt_txs
        .iter()
        .find(|t| t["id"].as_str() == Some(tx3_id))
        .expect("transaksi utang kedua harus ada di detail utang");
    let tx3_items = tx3_debt["items"].as_array().unwrap();
    assert_eq!(tx3_items.len(), 1);
    assert_eq!(tx3_items[0]["product_name"], "Roti Bakar");
    assert_eq!(tx3_items[0]["quantity"], 2);
    assert_eq!(tx3_items[0]["unit_price"], 15_000);
    assert_eq!(tx3_items[0]["subtotal"], 30_000);

    // 6b. Transaksi yang sudah lunas tetap tampil di detail utang beserta itemnya
    let (st, pay_off) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", tx2_id),
            Some(&tok),
            Some(json!({ "amount": 20000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(pay_off["data"]["remaining_debt"], 0);
    assert_eq!(pay_off["data"]["payment_status"], "PAID");

    let (st, debt_detail_after_paid) = app
        .request(
            Method::GET,
            &format!("/api/v1/debts/customers/{}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let paid_tx = debt_detail_after_paid["data"]["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"].as_str() == Some(tx2_id.as_str()))
        .expect("transaksi lunas harus tetap ada di riwayat utang");
    assert_eq!(paid_tx["payment_status"], "PAID");
    assert_eq!(paid_tx["remaining_debt"], 0);
    let paid_items = paid_tx["items"].as_array().unwrap();
    assert_eq!(paid_items.len(), 1);
    assert_eq!(paid_items[0]["product_name"], "Kopi Tubruk");
    assert_eq!(paid_items[0]["quantity"], 5);
    assert_eq!(paid_items[0]["subtotal"], 50_000);

    // 7. Void paid transaction creates VOID_REFUND adjustment & restores stock (never deletes payment!)
    let (st, voided) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/void", tx1_id),
            Some(&tok),
            Some(json!({ "reason": "Salah pesanan" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(voided["data"]["transaction_status"], "VOIDED");
    assert_eq!(
        voided["data"]["adjustments"][0]["adjustment_type"],
        "VOID_REFUND"
    );
    assert_eq!(voided["data"]["adjustments"][0]["amount"], 35_000);
    assert_eq!(voided["data"]["payments"].as_array().unwrap().len(), 1);

    // Stock restored by 2 (10 - 2 - 5 + 2 = 5)
    let (_, p_restored) = app
        .request(
            Method::GET,
            &format!("/api/v1/products/{}", kopi),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(p_restored["data"]["stock"], 5);
}

#[tokio::test]
async fn dashboard_and_reports_financial_separation_and_timezone() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Laporan").await;
    let kopi = app.create_product(&tok, "Es Kopi", 20_000, None).await;
    let cust = app
        .create_customer(&tok, "Rina", Some("081999888777"), false)
        .await;

    // Day 1 (today in Asia/Jakarta): 1 CASH 20,000 + 1 CREDIT 40,000 (initial 0)
    let (_, cash_tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "transaction_type": "CASH",
                "items": [{ "product_id": kopi, "quantity": 1 }]
            })),
            &[],
        )
        .await;
    let (_, credit_tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": kopi, "quantity": 2 }]
            })),
            &[],
        )
        .await;

    // Move BOTH transactions back to YESTERDAY (in Asia/Jakarta) and record debt payment TODAY.
    let today_jkt = Utc::now()
        .with_timezone(&chrono_tz::Asia::Jakarta)
        .date_naive();
    let yesterday_jkt = today_jkt - Duration::days(1);
    let yesterday_utc = warungpos::modules::transactions::service::naive_date_start_utc(
        yesterday_jkt,
        chrono_tz::Asia::Jakarta,
    ) + Duration::hours(12);

    let cash_id = Uuid::parse_str(cash_tx["data"]["id"].as_str().unwrap()).unwrap();
    let credit_id = Uuid::parse_str(credit_tx["data"]["id"].as_str().unwrap()).unwrap();

    sqlx::query("UPDATE transactions SET created_at = $1 WHERE id IN ($2, $3)")
        .bind(yesterday_utc)
        .bind(cash_id)
        .bind(credit_id)
        .execute(&app.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE transaction_payments SET paid_at = $1 WHERE transaction_id = $2")
        .bind(yesterday_utc)
        .bind(cash_id)
        .execute(&app.pool)
        .await
        .unwrap();

    // Debt payment TODAY: 25,000
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", credit_id),
            Some(&tok),
            Some(json!({ "amount": 25000, "payment_method": "CASH" })),
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);

    // Dashboard (TODAY): total_sales = 0, cash_received = 25,000, debt_payments_received = 25,000, outstanding_debt = 15,000
    let (st, dash) = app
        .request(
            Method::GET,
            "/api/v1/dashboard/summary",
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dash["data"]["total_sales"], 0);
    assert_eq!(dash["data"]["cash_received"], 25_000);
    assert_eq!(dash["data"]["new_debt"], 0);
    assert_eq!(dash["data"]["debt_payments_received"], 25_000);
    assert_eq!(dash["data"]["outstanding_debt"], 15_000);

    // Daily report for YESTERDAY: total_sales = 60,000, cash_received = 20,000, new_debt = 40,000
    let (st, yrep) = app
        .request(
            Method::GET,
            &format!("/api/v1/reports/daily?date={}", yesterday_jkt),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(yrep["data"]["total_sales"], 60_000);
    assert_eq!(yrep["data"]["cash_received"], 20_000);
    assert_eq!(yrep["data"]["new_debt"], 40_000);
    assert_eq!(yrep["data"]["debt_payments_received"], 0);
}

#[tokio::test]
async fn app_version_endpoint_is_public() {
    let app = TestApp::new().await;
    let manifest_path = std::path::Path::new(&app.config.releases_dir).join("latest.json");
    let _ = std::fs::remove_file(&manifest_path);

    // 1. Falls back to AppConfig when latest.json does not exist
    let (st, body) = app
        .request(Method::GET, "/api/v1/app/version", None, None, &[])
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["latest_version"], "1.2.0");
    assert_eq!(body["data"]["latest_build_number"], 3);
    assert_eq!(body["data"]["min_supported_build_number"], 2);
    assert_eq!(body["data"]["force_update"], false);
    assert_eq!(
        body["data"]["download_url"],
        "https://example.com/warungpos-v1.2.0.apk"
    );

    // 2. Live override from releases/latest.json without restarting backend
    std::fs::create_dir_all(&app.config.releases_dir).unwrap();
    let manifest = json!({
        "latest_version": "2.0.0",
        "latest_build_number": 10,
        "min_supported_build_number": 9,
        "force_update": true,
        "download_url": "https://example.com/releases/warungpos-v2.0.0.apk",
        "release_notes": "Rilis otomatis dari latest.json"
    });
    std::fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();

    let (st2, body2) = app
        .request(Method::GET, "/api/v1/app/version", None, None, &[])
        .await;
    let _ = std::fs::remove_file(&manifest_path);

    assert_eq!(st2, StatusCode::OK);
    assert_eq!(body2["data"]["latest_version"], "2.0.0");
    assert_eq!(body2["data"]["latest_build_number"], 10);
    assert_eq!(body2["data"]["min_supported_build_number"], 9);
    assert_eq!(body2["data"]["force_update"], true);
    assert_eq!(
        body2["data"]["release_notes"],
        "Rilis otomatis dari latest.json"
    );
}

#[tokio::test]
async fn financial_audit_edge_cases_idempotency_void_and_credit_guards() {
    let app = TestApp::new().await;
    let (_, tok, _) = app.register_owner("Warkop Audit").await;

    // 6. Reject selling_price above safe upper bound (10_000_000_000_000)
    let (st_huge, _) = app
        .request(
            Method::POST,
            "/api/v1/products",
            Some(&tok),
            Some(json!({
                "name": "Produk Sultan",
                "selling_price": 10_000_000_000_001_i64
            })),
            &[],
        )
        .await;
    assert_eq!(st_huge, StatusCode::UNPROCESSABLE_ENTITY);

    let free_prod = app.create_product(&tok, "Gratis", 0, None).await;
    let tracked_prod = app
        .create_product(&tok, "Kopi Audit", 10_000, Some(10))
        .await;
    let untracked_prod = app
        .create_product(&tok, "Teh Tanpa Stok", 5_000, None)
        .await;
    let cust = app
        .create_customer(&tok, "AuditCust", Some("081234000099"), true)
        .await;

    // 1. Reject CREDIT with total_amount == 0 and initial_payment == total_amount
    let (st_zero_credit, _) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": free_prod, "quantity": 1 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st_zero_credit, StatusCode::UNPROCESSABLE_ENTITY);

    let (st_full_credit, _) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "customer_id": cust,
                "transaction_type": "CREDIT",
                "items": [{ "product_id": tracked_prod, "quantity": 1 }],
                "initial_payment": 10_000
            })),
            &[],
        )
        .await;
    assert_eq!(st_full_credit, StatusCode::UNPROCESSABLE_ENTITY);

    // 2. Reject add_payment on CASH transaction
    let (st_cash, cash_tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "transaction_type": "CASH",
                "items": [{ "product_id": tracked_prod, "quantity": 1 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st_cash, StatusCode::CREATED);
    let cash_tx_id = cash_tx["data"]["id"].as_str().unwrap();
    let (st_pay_cash, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", cash_tx_id),
            Some(&tok),
            Some(json!({ "amount": 1000 })),
            &[],
        )
        .await;
    assert_eq!(st_pay_cash, StatusCode::UNPROCESSABLE_ENTITY);

    // 4. Concurrent POST /api/v1/transactions with same Idempotency-Key -> same tx id, stock deducted once
    // Stock before: 10 - 1 (from cash tx above) = 9
    let concurrent_key = format!("audit-conc-{}", uuid::Uuid::new_v4().simple());
    let conc_headers = [("idempotency-key", concurrent_key.as_str())];
    let payload = json!({
        "customer_id": cust,
        "transaction_type": "CREDIT",
        "items": [{ "product_id": tracked_prod, "quantity": 2 }]
    });
    let ((st_a, body_a), (st_b, body_b)) = tokio::join!(
        app.request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(payload.clone()),
            &conc_headers,
        ),
        app.request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(payload),
            &conc_headers,
        ),
    );
    assert_eq!(st_a, StatusCode::CREATED, "req A failed: {}", body_a);
    assert_eq!(st_b, StatusCode::CREATED, "req B failed: {}", body_b);
    let credit_tx_id = body_a["data"]["id"].as_str().unwrap();
    assert_eq!(credit_tx_id, body_b["data"]["id"].as_str().unwrap());

    let (_, p_after_conc) = app
        .request(
            Method::GET,
            &format!("/api/v1/products/{}", tracked_prod),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(p_after_conc["data"]["stock"], 7);

    // 3. Payment Idempotency-Key replay returns identical payment id; conflict with different amount returns 409
    let pay_key = format!("audit-pay-{}", uuid::Uuid::new_v4().simple());
    let (st_p1, p1) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", credit_tx_id),
            Some(&tok),
            Some(json!({ "amount": 5_000, "payment_method": "CASH" })),
            &[("idempotency-key", &pay_key)],
        )
        .await;
    assert_eq!(st_p1, StatusCode::CREATED, "pay1 failed: {}", p1);
    let pay_id = p1["data"]["payment"]["id"].as_str().unwrap();

    let (st_p2, p2) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", credit_tx_id),
            Some(&tok),
            Some(json!({ "amount": 5_000, "payment_method": "CASH" })),
            &[("idempotency-key", &pay_key)],
        )
        .await;
    assert_eq!(st_p2, StatusCode::CREATED);
    assert_eq!(p2["data"]["payment"]["id"].as_str().unwrap(), pay_id);
    assert_eq!(p2["data"]["total_paid"], 5_000);

    let (st_p_conflict, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/payments", credit_tx_id),
            Some(&tok),
            Some(json!({ "amount": 6_000, "payment_method": "CASH" })),
            &[("idempotency-key", &pay_key)],
        )
        .await;
    assert_eq!(st_p_conflict, StatusCode::CONFLICT);

    // 5a. Voiding CREDIT tx sets remaining_debt == 0 and hides its payment from debt history & /payments
    let (st_void, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/void", credit_tx_id),
            Some(&tok),
            Some(json!({ "reason": "Audit void test" })),
            &[],
        )
        .await;
    assert_eq!(st_void, StatusCode::OK);

    let (_, void_detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/transactions/{}", credit_tx_id),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(void_detail["data"]["remaining_debt"], 0);

    let (_, debt_detail) = app
        .request(
            Method::GET,
            &format!("/api/v1/debts/customers/{}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(
        debt_detail["data"]["payment_history"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let (_, pay_list) = app
        .request(
            Method::GET,
            &format!("/api/v1/payments?customer_id={}", cust),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(pay_list["data"].as_array().unwrap().len(), 0);

    // 5b. Voiding tx created when stock was NULL must NOT inflate stock after stock tracking is enabled
    let (st_untracked, untracked_tx) = app
        .request(
            Method::POST,
            "/api/v1/transactions",
            Some(&tok),
            Some(json!({
                "transaction_type": "CASH",
                "items": [{ "product_id": untracked_prod, "quantity": 3 }]
            })),
            &[],
        )
        .await;
    assert_eq!(st_untracked, StatusCode::CREATED);
    let untracked_tx_id = untracked_tx["data"]["id"].as_str().unwrap();

    // Enable stock = 10 later
    let (st_upd, _) = app
        .request(
            Method::PATCH,
            &format!("/api/v1/products/{}", untracked_prod),
            Some(&tok),
            Some(json!({ "stock": 10 })),
            &[],
        )
        .await;
    assert_eq!(st_upd, StatusCode::OK);

    // Void old tx -> stock must remain 10, NOT 13!
    let (st_void_u, _) = app
        .request(
            Method::POST,
            &format!("/api/v1/transactions/{}/void", untracked_tx_id),
            Some(&tok),
            Some(json!({ "reason": "Audit phantom stock" })),
            &[],
        )
        .await;
    assert_eq!(st_void_u, StatusCode::OK);

    let (_, p_after_void) = app
        .request(
            Method::GET,
            &format!("/api/v1/products/{}", untracked_prod),
            Some(&tok),
            None,
            &[],
        )
        .await;
    assert_eq!(p_after_void["data"]["stock"], 10);
}
