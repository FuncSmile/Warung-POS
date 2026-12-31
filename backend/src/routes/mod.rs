use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, Method, StatusCode},
    middleware,
    response::IntoResponse,
    routing::{get, patch, post, put},
    Json, Router,
};
use serde_json::json;
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
    trace::TraceLayer,
};
use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    infrastructure::response::ApiResponse,
    middleware::rate_limit::rate_limit_middleware,
    modules::{
        auth, customers, debts, payments, products, reminders, reports, transactions, whatsapp,
    },
    state::AppState,
};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "WarungPOS REST API",
        version = "1.0.0",
        description = "API Backend untuk aplikasi WarungPOS MVP"
    ),
    modifiers(&SecurityAddon),
    paths(
        app_version,
        auth::handler::register,
        auth::handler::login,
        auth::handler::refresh,
        auth::handler::logout,
        auth::handler::get_me,
        auth::handler::update_me,
        auth::handler::change_password,
        products::handler::list_categories,
        products::handler::create_category,
        products::handler::update_category,
        products::handler::list_products,
        products::handler::get_product,
        products::handler::create_product,
        products::handler::update_product,
        products::handler::archive_product,
        customers::handler::list_customers,
        customers::handler::create_customer,
        customers::handler::get_customer,
        customers::handler::update_customer,
        customers::handler::delete_customer,
        customers::handler::customer_transactions,
        customers::handler::customer_debts,
        customers::handler::customer_balance,
        transactions::handler::list_transactions,
        transactions::handler::create_transaction,
        transactions::handler::get_transaction,
        transactions::handler::void_transaction,
        payments::handler::add_payment,
        payments::handler::add_customer_payment,
        payments::handler::list_transaction_payments,
        payments::handler::list_payments,
        payments::handler::get_payment,
        debts::handler::list_debts,
        debts::handler::debt_summary,
        debts::handler::customer_debt_detail,
        reports::handler::dashboard_summary,
        reports::handler::daily_report,
        reports::handler::monthly_report,
        reports::handler::yearly_report,
        reports::handler::sales_report,
        reports::handler::payments_report,
        reports::handler::products_report,
        reminders::handler::list_reminders,
        reminders::handler::list_history,
        reminders::handler::get_settings,
        reminders::handler::update_settings,
        reminders::handler::get_reminder,
        reminders::handler::manual_open,
        reminders::handler::manual_confirm,
        reminders::handler::cancel_reminder,
        whatsapp::handler::get_settings,
        whatsapp::handler::update_settings,
        whatsapp::handler::test_connection,
        whatsapp::handler::list_messages,
    )
)]
pub struct ApiDoc;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct AppVersionDto {
    pub latest_version: String,
    pub latest_build_number: i32,
    pub min_supported_build_number: i32,
    #[serde(default)]
    pub force_update: bool,
    pub download_url: String,
    #[serde(default)]
    pub release_notes: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/app/version",
    tag = "App",
    responses((status = 200, description = "Informasi versi aplikasi", body = ApiResponse<AppVersionDto>))
)]
pub async fn app_version(State(state): State<AppState>) -> impl IntoResponse {
    let manifest_path = std::path::Path::new(&state.config.releases_dir).join("latest.json");
    let dto = if let Ok(raw) = tokio::fs::read_to_string(&manifest_path).await {
        match serde_json::from_str::<AppVersionDto>(&raw) {
            Ok(parsed) => parsed,
            Err(err) => {
                tracing::warn!(error = %err, "Invalid releases/latest.json; falling back to env config");
                AppVersionDto {
                    latest_version: state.config.mobile_latest_version.clone(),
                    latest_build_number: state.config.mobile_latest_build_number,
                    min_supported_build_number: state.config.mobile_min_supported_build_number,
                    force_update: state.config.mobile_force_update,
                    download_url: state.config.mobile_apk_download_url.clone(),
                    release_notes: state.config.mobile_release_notes.clone(),
                }
            }
        }
    } else {
        AppVersionDto {
            latest_version: state.config.mobile_latest_version.clone(),
            latest_build_number: state.config.mobile_latest_build_number,
            min_supported_build_number: state.config.mobile_min_supported_build_number,
            force_update: state.config.mobile_force_update,
            download_url: state.config.mobile_apk_download_url.clone(),
            release_notes: state.config.mobile_release_notes.clone(),
        }
    };
    ApiResponse::ok("Informasi versi aplikasi berhasil diambil", dto)
}

async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let db_ok = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .is_ok();

    let status = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status,
        Json(json!({
            "success": db_ok,
            "service": "warungpos-api",
            "version": "1.0.0",
            "database": if db_ok { "connected" } else { "disconnected" },
            "timestamp": chrono::Utc::now()
        })),
    )
}

pub fn build_router(state: AppState) -> Router {
    let cors = if state.config.cors_allowed_origins.trim() == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                header::ACCEPT,
                header::HeaderName::from_static("idempotency-key"),
            ])
    } else {
        let origins: Vec<header::HeaderValue> = state
            .config
            .cors_allowed_origins
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                header::ACCEPT,
                header::HeaderName::from_static("idempotency-key"),
            ])
    };

    let auth_rate_limited = Router::new()
        .route("/register", post(auth::handler::register))
        .route("/login", post(auth::handler::login))
        .layer(middleware::from_fn_with_state(
            state.auth_limiter.clone(),
            rate_limit_middleware,
        ));

    let password_rate_limited = Router::new()
        .route("/password", put(auth::handler::change_password))
        .layer(middleware::from_fn_with_state(
            state.sensitive_limiter.clone(),
            rate_limit_middleware,
        ));

    let wa_test_rate_limited = Router::new()
        .route("/whatsapp/test", post(whatsapp::handler::test_connection))
        .layer(middleware::from_fn_with_state(
            state.sensitive_limiter.clone(),
            rate_limit_middleware,
        ));

    let webhook_routes = Router::new()
        .route(
            "/webhooks/whatsapp",
            get(whatsapp::handler::verify_webhook).post(whatsapp::handler::receive_webhook),
        )
        .route(
            "/webhooks/fonnte",
            post(whatsapp::handler::receive_fonnte_webhook),
        )
        .layer(middleware::from_fn_with_state(
            state.sensitive_limiter.clone(),
            rate_limit_middleware,
        ));

    let api_v1 = Router::new()
        .route("/app/version", get(app_version))
        .nest(
            "/auth",
            Router::new()
                .merge(auth_rate_limited)
                .merge(password_rate_limited)
                .route("/refresh", post(auth::handler::refresh))
                .route("/logout", post(auth::handler::logout))
                .route(
                    "/me",
                    get(auth::handler::get_me).patch(auth::handler::update_me),
                ),
        )
        .route(
            "/categories",
            get(products::handler::list_categories).post(products::handler::create_category),
        )
        .route("/categories/:id", patch(products::handler::update_category))
        .route(
            "/products",
            get(products::handler::list_products).post(products::handler::create_product),
        )
        .route(
            "/products/:id",
            get(products::handler::get_product)
                .patch(products::handler::update_product)
                .delete(products::handler::archive_product),
        )
        .route(
            "/uploads/products",
            post(products::handler::upload_product_image).layer(DefaultBodyLimit::max(
                state.config.max_upload_bytes + 1024 * 1024,
            )),
        )
        .route(
            "/customers",
            get(customers::handler::list_customers).post(customers::handler::create_customer),
        )
        .route(
            "/customers/:id",
            get(customers::handler::get_customer)
                .patch(customers::handler::update_customer)
                .delete(customers::handler::delete_customer),
        )
        .route(
            "/customers/:id/transactions",
            get(customers::handler::customer_transactions),
        )
        .route(
            "/customers/:id/debts",
            get(customers::handler::customer_debts),
        )
        .route(
            "/customers/:id/balance",
            get(customers::handler::customer_balance),
        )
        .route(
            "/transactions",
            get(transactions::handler::list_transactions)
                .post(transactions::handler::create_transaction),
        )
        .route(
            "/transactions/:id",
            get(transactions::handler::get_transaction),
        )
        .route(
            "/transactions/:id/void",
            post(transactions::handler::void_transaction),
        )
        .route(
            "/transactions/:id/payments",
            get(payments::handler::list_transaction_payments).post(payments::handler::add_payment),
        )
        .route("/payments", get(payments::handler::list_payments))
        .route("/payments/:id", get(payments::handler::get_payment))
        .route("/debts", get(debts::handler::list_debts))
        .route("/debts/summary", get(debts::handler::debt_summary))
        .route(
            "/debts/customers/:id",
            get(debts::handler::customer_debt_detail),
        )
        .route(
            "/debts/customers/:id/payments",
            post(payments::handler::add_customer_payment),
        )
        .route(
            "/dashboard/summary",
            get(reports::handler::dashboard_summary),
        )
        .route("/reports/daily", get(reports::handler::daily_report))
        .route("/reports/monthly", get(reports::handler::monthly_report))
        .route("/reports/yearly", get(reports::handler::yearly_report))
        .route("/reports/sales", get(reports::handler::sales_report))
        .route("/reports/payments", get(reports::handler::payments_report))
        .route("/reports/products", get(reports::handler::products_report))
        .route("/reminders", get(reminders::handler::list_reminders))
        .route("/reminders/history", get(reminders::handler::list_history))
        .route(
            "/reminders/settings",
            get(reminders::handler::get_settings).put(reminders::handler::update_settings),
        )
        .route("/reminders/:id", get(reminders::handler::get_reminder))
        .route(
            "/reminders/:id/manual/open",
            post(reminders::handler::manual_open),
        )
        .route(
            "/reminders/:id/manual/confirm",
            post(reminders::handler::manual_confirm),
        )
        .route(
            "/reminders/:id/cancel",
            post(reminders::handler::cancel_reminder),
        )
        .route(
            "/whatsapp/settings",
            get(whatsapp::handler::get_settings).put(whatsapp::handler::update_settings),
        )
        .merge(wa_test_rate_limited)
        .route("/whatsapp/messages", get(whatsapp::handler::list_messages))
        .merge(webhook_routes);

    Router::new()
        .route("/health", get(health_check))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest_service("/uploads", ServeDir::new(&state.config.upload_dir))
        .nest_service("/releases", ServeDir::new(&state.config.releases_dir))
        .nest("/api/v1", api_v1)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
