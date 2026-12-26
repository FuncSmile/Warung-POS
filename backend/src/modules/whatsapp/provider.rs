use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ProviderSendRequest {
    /// `"FONNTE"` or `"META_CLOUD_API"`.
    pub provider_type: String,
    pub phone_number_id: String,
    pub access_token: String,
    pub recipient_phone: String,
    pub template_name: Option<String>,
    pub template_params: Vec<String>,
    pub text_body: String,
}

#[derive(Debug, Clone)]
pub struct ProviderSendSuccess {
    pub message_id: String,
    pub http_status: u16,
}

#[derive(Debug, Clone)]
pub struct ProviderSendError {
    pub http_status: Option<u16>,
    pub error_code: Option<String>,
    pub message: String,
    pub is_permanent: bool,
}

#[async_trait]
pub trait WhatsAppProvider: Send + Sync {
    async fn send_message(
        &self,
        req: ProviderSendRequest,
    ) -> Result<ProviderSendSuccess, ProviderSendError>;
}

/// Fonnte WhatsApp Gateway provider (`POST {base_url}/send`, raw `Authorization: <token>`).
pub struct FonnteProvider {
    client: Client,
    base_url: String,
}

impl FonnteProvider {
    pub fn new(base_url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("reqwest client build");
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }
}

fn extract_fonnte_status(val: &Value) -> Option<bool> {
    match val.get("status") {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::String(s)) => match s.trim().to_lowercase().as_str() {
            "true" | "success" | "1" | "ok" => Some(true),
            "false" | "failed" | "error" | "0" => Some(false),
            _ => None,
        },
        Some(Value::Number(n)) => n.as_i64().map(|i| i != 0),
        _ => None,
    }
}

fn value_to_non_empty_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn extract_fonnte_message_id(val: &Value) -> Option<String> {
    match val.get("id") {
        Some(Value::Array(arr)) => arr.iter().find_map(value_to_non_empty_string),
        Some(other) => value_to_non_empty_string(other),
        None => None,
    }
}

fn extract_fonnte_reason(val: &Value) -> Option<String> {
    ["reason", "detail", "message"].into_iter().find_map(|key| {
        val.get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    })
}

fn is_permanent_fonnte_error(http_status: u16, reason: &str) -> bool {
    if matches!(http_status, 401 | 403 | 404) {
        return true;
    }
    let lower = reason.to_lowercase();
    lower.contains("invalid token")
        || lower.contains("unauthorized")
        || lower.contains("invalid target")
        || lower.contains("not registered")
        || lower.contains("blocked")
}

#[async_trait]
impl WhatsAppProvider for FonnteProvider {
    async fn send_message(
        &self,
        req: ProviderSendRequest,
    ) -> Result<ProviderSendSuccess, ProviderSendError> {
        let url = format!("{}/send", self.base_url);
        let target_digits: String = req
            .recipient_phone
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect();

        let payload = json!({
            "target": target_digits,
            "message": req.text_body,
            "countryCode": "62",
        });

        let resp = self
            .client
            .post(&url)
            .header("Authorization", req.access_token.trim())
            .json(&payload)
            .send()
            .await
            .map_err(|e| ProviderSendError {
                http_status: None,
                error_code: Some("NETWORK_ERROR".to_string()),
                message: format!("Koneksi ke Fonnte API gagal: {}", e),
                is_permanent: false,
            })?;

        let status = resp.status().as_u16();
        let body_text = resp.text().await.unwrap_or_default();
        let parsed = serde_json::from_str::<Value>(&body_text).ok();

        if (200..300).contains(&status) {
            if let Some(body) = parsed {
                let explicit_status = extract_fonnte_status(&body);
                let message_id_opt = extract_fonnte_message_id(&body);
                let process_ok = body
                    .get("process")
                    .and_then(|v| v.as_str())
                    .map(|p| matches!(p.trim().to_lowercase().as_str(), "processing" | "success"))
                    .unwrap_or(false);

                match explicit_status {
                    Some(true) => {
                        let message_id = message_id_opt
                            .unwrap_or_else(|| format!("fonnte.{}", Uuid::new_v4().simple()));
                        return Ok(ProviderSendSuccess {
                            message_id,
                            http_status: status,
                        });
                    }
                    Some(false) => {
                        let reason = extract_fonnte_reason(&body)
                            .unwrap_or_else(|| "Fonnte menolak pengiriman pesan".to_string());
                        let is_permanent = is_permanent_fonnte_error(status, &reason);
                        return Err(ProviderSendError {
                            http_status: Some(status),
                            error_code: Some("FONNTE_REJECTED".to_string()),
                            message: reason,
                            is_permanent,
                        });
                    }
                    None if process_ok || message_id_opt.is_some() => {
                        let message_id = message_id_opt
                            .unwrap_or_else(|| format!("fonnte.{}", Uuid::new_v4().simple()));
                        return Ok(ProviderSendSuccess {
                            message_id,
                            http_status: status,
                        });
                    }
                    None => {
                        let reason = extract_fonnte_reason(&body)
                            .unwrap_or_else(|| "Respons Fonnte API tidak valid".to_string());
                        return Err(ProviderSendError {
                            http_status: Some(status),
                            error_code: Some("INVALID_RESPONSE".to_string()),
                            message: reason,
                            is_permanent: false,
                        });
                    }
                }
            }
            return Err(ProviderSendError {
                http_status: Some(status),
                error_code: Some("INVALID_RESPONSE".to_string()),
                message: "Respons Fonnte API tidak valid".to_string(),
                is_permanent: false,
            });
        }

        let reason = parsed
            .as_ref()
            .and_then(extract_fonnte_reason)
            .unwrap_or_else(|| format!("Fonnte API HTTP {}", status));
        let is_permanent = is_permanent_fonnte_error(status, &reason);
        Err(ProviderSendError {
            http_status: Some(status),
            error_code: Some(format!("FONNTE_HTTP_{}", status)),
            message: reason,
            is_permanent,
        })
    }
}

pub struct MetaCloudApiProvider {
    client: Client,
    base_url: String,
    api_version: String,
}

impl MetaCloudApiProvider {
    pub fn new(base_url: String, api_version: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("reqwest client build");
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_version,
        }
    }
}

#[derive(Debug, Deserialize)]
struct MetaSuccessResponse {
    messages: Option<Vec<MetaMessageId>>,
}

#[derive(Debug, Deserialize)]
struct MetaMessageId {
    id: String,
}

#[derive(Debug, Deserialize)]
struct MetaErrorWrapper {
    error: Option<MetaErrorDetail>,
}

#[derive(Debug, Deserialize)]
struct MetaErrorDetail {
    message: Option<String>,
    code: Option<i64>,
}

fn is_permanent_meta_error(http_status: u16, code: Option<i64>) -> bool {
    if matches!(http_status, 401 | 403 | 404) {
        return true;
    }
    if http_status == 400 {
        return matches!(
            code,
            Some(100 | 131026 | 131030 | 131047 | 131051 | 132000 | 132001 | 132012 | 190) | None
        );
    }
    false
}

#[async_trait]
impl WhatsAppProvider for MetaCloudApiProvider {
    async fn send_message(
        &self,
        req: ProviderSendRequest,
    ) -> Result<ProviderSendSuccess, ProviderSendError> {
        let url = format!(
            "{}/{}/{}/messages",
            self.base_url, self.api_version, req.phone_number_id
        );
        let to_digits: String = req
            .recipient_phone
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect();

        let payload =
            if let Some(template_name) = req.template_name.filter(|s| !s.trim().is_empty()) {
                let params: Vec<_> = req
                    .template_params
                    .into_iter()
                    .map(|text| json!({ "type": "text", "text": text }))
                    .collect();
                let components = if params.is_empty() {
                    json!([])
                } else {
                    json!([{ "type": "body", "parameters": params }])
                };
                json!({
                    "messaging_product": "whatsapp",
                    "recipient_type": "individual",
                    "to": to_digits,
                    "type": "template",
                    "template": {
                        "name": template_name,
                        "language": { "code": "id" },
                        "components": components
                    }
                })
            } else {
                json!({
                    "messaging_product": "whatsapp",
                    "recipient_type": "individual",
                    "to": to_digits,
                    "type": "text",
                    "text": {
                        "preview_url": false,
                        "body": req.text_body
                    }
                })
            };

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&req.access_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| ProviderSendError {
                http_status: None,
                error_code: Some("NETWORK_ERROR".to_string()),
                message: format!("Koneksi ke WhatsApp Cloud API gagal: {}", e),
                is_permanent: false,
            })?;

        let status = resp.status().as_u16();
        let body_text = resp.text().await.unwrap_or_default();

        if (200..300).contains(&status) {
            let parsed: MetaSuccessResponse =
                serde_json::from_str(&body_text).map_err(|_| ProviderSendError {
                    http_status: Some(status),
                    error_code: Some("INVALID_RESPONSE".to_string()),
                    message: "Respons WhatsApp Cloud API tidak valid".to_string(),
                    is_permanent: false,
                })?;
            let message_id = parsed
                .messages
                .and_then(|mut m| m.pop())
                .map(|m| m.id)
                .ok_or_else(|| ProviderSendError {
                    http_status: Some(status),
                    error_code: Some("MISSING_MESSAGE_ID".to_string()),
                    message: "Message ID tidak ditemukan pada respons WhatsApp Cloud API"
                        .to_string(),
                    is_permanent: false,
                })?;
            Ok(ProviderSendSuccess {
                message_id,
                http_status: status,
            })
        } else {
            let parsed = serde_json::from_str::<MetaErrorWrapper>(&body_text).ok();
            let err_code_num = parsed
                .as_ref()
                .and_then(|w| w.error.as_ref())
                .and_then(|e| e.code);
            let err_msg = parsed
                .and_then(|w| w.error)
                .and_then(|e| e.message)
                .unwrap_or_else(|| format!("WhatsApp Cloud API HTTP {}", status));
            let is_permanent = is_permanent_meta_error(status, err_code_num);
            Err(ProviderSendError {
                http_status: Some(status),
                error_code: err_code_num.map(|c| c.to_string()),
                message: err_msg,
                is_permanent,
            })
        }
    }
}

/// Dispatches outbound messages to Fonnte or Meta Cloud API based on `req.provider_type`.
pub struct RoutingWhatsAppProvider {
    fonnte: FonnteProvider,
    meta: MetaCloudApiProvider,
}

impl RoutingWhatsAppProvider {
    pub fn new(fonnte_base_url: String, meta_base_url: String, meta_api_version: String) -> Self {
        Self {
            fonnte: FonnteProvider::new(fonnte_base_url),
            meta: MetaCloudApiProvider::new(meta_base_url, meta_api_version),
        }
    }
}

#[async_trait]
impl WhatsAppProvider for RoutingWhatsAppProvider {
    async fn send_message(
        &self,
        req: ProviderSendRequest,
    ) -> Result<ProviderSendSuccess, ProviderSendError> {
        match req.provider_type.trim().to_uppercase().as_str() {
            "META_CLOUD_API" => self.meta.send_message(req).await,
            _ => self.fonnte.send_message(req).await,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RecordedMockCall {
    pub provider_type: String,
    pub phone_number_id: String,
    pub recipient_phone: String,
    pub template_name: Option<String>,
    pub text_body: String,
}

#[derive(Debug, Clone)]
pub enum MockBehavior {
    AlwaysSucceed { prefix: String },
    AlwaysFail(ProviderSendError),
    Sequence(Vec<Result<ProviderSendSuccess, ProviderSendError>>),
}

/// Thread-safe mock provider for automated testing (never sends real WhatsApp messages).
pub struct MockWhatsAppProvider {
    behavior: Mutex<MockBehavior>,
    calls: Arc<Mutex<Vec<RecordedMockCall>>>,
    seq_index: Mutex<usize>,
}

impl MockWhatsAppProvider {
    pub fn succeeding(prefix: impl Into<String>) -> Self {
        Self {
            behavior: Mutex::new(MockBehavior::AlwaysSucceed {
                prefix: prefix.into(),
            }),
            calls: Arc::new(Mutex::new(Vec::new())),
            seq_index: Mutex::new(0),
        }
    }

    pub fn failing(err: ProviderSendError) -> Self {
        Self {
            behavior: Mutex::new(MockBehavior::AlwaysFail(err)),
            calls: Arc::new(Mutex::new(Vec::new())),
            seq_index: Mutex::new(0),
        }
    }

    pub fn sequence(results: Vec<Result<ProviderSendSuccess, ProviderSendError>>) -> Self {
        Self {
            behavior: Mutex::new(MockBehavior::Sequence(results)),
            calls: Arc::new(Mutex::new(Vec::new())),
            seq_index: Mutex::new(0),
        }
    }

    pub fn set_behavior(&self, behavior: MockBehavior) {
        *self.behavior.lock().unwrap() = behavior;
        *self.seq_index.lock().unwrap() = 0;
    }

    pub fn calls(&self) -> Vec<RecordedMockCall> {
        self.calls.lock().unwrap().clone()
    }

    pub fn call_count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}

#[async_trait]
impl WhatsAppProvider for MockWhatsAppProvider {
    async fn send_message(
        &self,
        req: ProviderSendRequest,
    ) -> Result<ProviderSendSuccess, ProviderSendError> {
        let idx = {
            let mut calls = self.calls.lock().unwrap();
            calls.push(RecordedMockCall {
                provider_type: req.provider_type,
                phone_number_id: req.phone_number_id,
                recipient_phone: req.recipient_phone,
                template_name: req.template_name,
                text_body: req.text_body,
            });
            calls.len()
        };

        let behavior = self.behavior.lock().unwrap().clone();
        match behavior {
            MockBehavior::AlwaysSucceed { prefix } => Ok(ProviderSendSuccess {
                message_id: format!("wamid.{}.{}", prefix, idx),
                http_status: 200,
            }),
            MockBehavior::AlwaysFail(err) => Err(err),
            MockBehavior::Sequence(results) => {
                let mut cursor = self.seq_index.lock().unwrap();
                let current = *cursor;
                *cursor += 1;
                results.get(current).cloned().unwrap_or_else(|| {
                    Err(ProviderSendError {
                        http_status: Some(500),
                        error_code: Some("MOCK_EXHAUSTED".to_string()),
                        message: "Mock sequence exhausted".to_string(),
                        is_permanent: false,
                    })
                })
            }
        }
    }
}
