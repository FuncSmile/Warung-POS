#![allow(dead_code)]

use std::sync::Arc;

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use warungpos::{
    config::AppConfig,
    infrastructure::database::{create_pool, run_migrations},
    modules::whatsapp::provider::MockWhatsAppProvider,
    routes::build_router,
    state::AppState,
};

pub const DEFAULT_TEST_DB_URL: &str =
    "postgres://devuser:devpassword@127.0.0.1:5432/warungpos_test";

fn resolve_test_db_url() -> String {
    std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| DEFAULT_TEST_DB_URL.to_string())
}

pub struct TestApp {
    pub router: Router,
    pub pool: PgPool,
    pub config: AppConfig,
    pub mock_wa: Arc<MockWhatsAppProvider>,
}

impl TestApp {
    pub async fn new() -> Self {
        let test_db_url = resolve_test_db_url();
        let pool = create_pool(&test_db_url)
            .await
            .expect("connect to test PostgreSQL (dev_postgres on 127.0.0.1:5432)");
        run_migrations(&pool).await.expect("run migrations");
        let config = AppConfig::for_test(test_db_url);
        let mock_wa = Arc::new(MockWhatsAppProvider::succeeding("test"));
        let state = AppState::with_provider(pool.clone(), config.clone(), mock_wa.clone());
        let router = build_router(state);
        Self {
            router,
            pool,
            config,
            mock_wa,
        }
    }

    pub async fn request(
        &self,
        method: Method,
        uri: &str,
        token: Option<&str>,
        body: Option<Value>,
        extra_headers: &[(&str, &str)],
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {}", t));
        }
        for (k, v) in extra_headers {
            builder = builder.header(*k, *v);
        }
        let req = if let Some(b) = body {
            builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&b).unwrap()))
                .unwrap()
        } else {
            builder.body(Body::empty()).unwrap()
        };

        let resp = self.router.clone().oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let parsed: Value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes).to_string() }));
        (status, parsed)
    }

    pub async fn raw_request(
        &self,
        method: Method,
        uri: &str,
        raw_body: Vec<u8>,
        headers: &[(&str, &str)],
    ) -> (StatusCode, String) {
        let mut builder = Request::builder().method(method).uri(uri);
        for (k, v) in headers {
            builder = builder.header(*k, *v);
        }
        let req = builder.body(Body::from(raw_body)).unwrap();
        let resp = self.router.clone().oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&bytes).to_string())
    }

    /// Registers a unique owner and returns (user_id, access_token, refresh_token).
    pub async fn register_owner(&self, shop_name: &str) -> (Uuid, String, String) {
        let email = format!("owner_{}@warung.test", Uuid::new_v4().simple());
        let (status, body) = self
            .request(
                Method::POST,
                "/api/v1/auth/register",
                None,
                Some(json!({
                    "name": "Owner Test",
                    "shop_name": shop_name,
                    "email": email,
                    "password": "Password123"
                })),
                &[],
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "register failed: {}", body);
        let user_id = Uuid::parse_str(body["data"]["user"]["id"].as_str().unwrap()).unwrap();
        let access = body["data"]["tokens"]["access_token"]
            .as_str()
            .unwrap()
            .to_string();
        let refresh = body["data"]["tokens"]["refresh_token"]
            .as_str()
            .unwrap()
            .to_string();
        (user_id, access, refresh)
    }

    pub async fn create_product(
        &self,
        token: &str,
        name: &str,
        price: i64,
        stock: Option<i32>,
    ) -> Uuid {
        let (status, body) = self
            .request(
                Method::POST,
                "/api/v1/products",
                Some(token),
                Some(json!({
                    "name": name,
                    "selling_price": price,
                    "cost_price": price / 2,
                    "stock": stock
                })),
                &[],
            )
            .await;
        assert_eq!(
            status,
            StatusCode::CREATED,
            "create product failed: {}",
            body
        );
        Uuid::parse_str(body["data"]["id"].as_str().unwrap()).unwrap()
    }

    pub async fn create_customer(
        &self,
        token: &str,
        name: &str,
        wa_phone: Option<&str>,
        opt_in: bool,
    ) -> Uuid {
        let (status, body) = self
            .request(
                Method::POST,
                "/api/v1/customers",
                Some(token),
                Some(json!({
                    "name": name,
                    "phone": wa_phone,
                    "whatsapp_phone": wa_phone,
                    "whatsapp_opt_in": opt_in,
                    "whatsapp_opt_in_source": if opt_in { Some("IN_STORE_VERBAL") } else { None }
                })),
                &[],
            )
            .await;
        assert_eq!(
            status,
            StatusCode::CREATED,
            "create customer failed: {}",
            body
        );
        Uuid::parse_str(body["data"]["id"].as_str().unwrap()).unwrap()
    }

    pub async fn enable_whatsapp(&self, token: &str) {
        let (status, body) = self
            .request(
                Method::PUT,
                "/api/v1/whatsapp/settings",
                Some(token),
                Some(json!({
                    "is_enabled": true,
                    "phone_number_id": "123456789012345",
                    "business_account_id": "987654321098765",
                    "access_token": "EAAG_secret_test_token_never_expose",
                    "notify_on_transaction": true,
                    "notify_on_payment": true
                })),
                &[],
            )
            .await;
        assert_eq!(status, StatusCode::OK, "enable wa failed: {}", body);
    }

    pub async fn enable_reminder(
        &self,
        token: &str,
        mode: &str,
        fallback_enabled: bool,
        delay_minutes: i32,
    ) {
        let (status, body) = self
            .request(
                Method::PUT,
                "/api/v1/reminders/settings",
                Some(token),
                Some(json!({
                    "is_enabled": true,
                    "delivery_mode": mode,
                    "fallback_enabled": fallback_enabled,
                    "fallback_delay_minutes": delay_minutes,
                    "reminder_template": null
                })),
                &[],
            )
            .await;
        assert_eq!(status, StatusCode::OK, "enable reminder failed: {}", body);
    }
}
