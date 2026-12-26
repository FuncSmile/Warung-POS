use std::{net::IpAddr, num::NonZeroU32, sync::Arc};

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use governor::{clock::DefaultClock, state::keyed::DefaultKeyedStateStore, Quota, RateLimiter};

use crate::infrastructure::error::AppError;

pub type KeyedLimiter = Arc<RateLimiter<String, DefaultKeyedStateStore<String>, DefaultClock>>;

pub fn build_limiter(per_minute: u32) -> KeyedLimiter {
    let max = NonZeroU32::new(per_minute.max(1)).expect("non-zero rate limit");
    let quota = Quota::per_minute(max);
    Arc::new(RateLimiter::keyed(quota))
}

fn extract_client_key(req: &Request) -> String {
    if let Some(fwd) = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
    {
        if let Some(first) = fwd
            .split(',')
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return first.to_string();
        }
    }
    if let Some(real_ip) = req.headers().get("x-real-ip").and_then(|v| v.to_str().ok()) {
        let trimmed = real_ip.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Some(addr) = req
        .extensions()
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
    {
        let ip: IpAddr = addr.0.ip();
        return ip.to_string();
    }
    "unknown".to_string()
}

pub async fn rate_limit_middleware(
    State(limiter): State<KeyedLimiter>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let key = extract_client_key(&req);
    if limiter.check_key(&key).is_err() {
        return Err(AppError::too_many_requests(
            "Terlalu banyak permintaan. Silakan coba lagi sebentar.",
        ));
    }
    Ok(next.run(req).await)
}
