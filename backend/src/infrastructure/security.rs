use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::infrastructure::error::{AppError, AppResult};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: String,
    pub email: String,
    pub token_type: String,
    pub jti: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| AppError::internal_msg("Gagal melakukan hash password"))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn validate_password_policy(password: &str) -> AppResult<()> {
    if password.len() < 8 {
        return Err(AppError::unprocessable(
            "WEAK_PASSWORD",
            "Password minimal 8 karakter",
        ));
    }
    let has_letter = password.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    if !has_letter || !has_digit {
        return Err(AppError::unprocessable(
            "WEAK_PASSWORD",
            "Password harus mengandung huruf dan angka",
        ));
    }
    Ok(())
}

pub fn generate_token(
    user_id: Uuid,
    email: &str,
    token_type: &str,
    secret: &str,
    ttl_secs: i64,
) -> AppResult<(String, chrono::DateTime<Utc>)> {
    let now = Utc::now();
    let expires_at = now + Duration::seconds(ttl_secs);
    let claims = TokenClaims {
        sub: user_id.to_string(),
        email: email.to_string(),
        token_type: token_type.to_string(),
        jti: Uuid::new_v4().to_string(),
        iat: now.timestamp(),
        exp: expires_at.timestamp(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::internal_msg("Gagal membuat token autentikasi"))?;

    Ok((token, expires_at))
}

pub fn verify_token(token: &str, secret: &str, expected_type: &str) -> AppResult<TokenClaims> {
    let data = decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::unauthorized("Token tidak valid atau telah kedaluwarsa"))?;

    if data.claims.token_type != expected_type {
        return Err(AppError::unauthorized("Tipe token tidak valid"));
    }
    Ok(data.claims)
}

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

fn derive_aes_key(key_material: &str) -> [u8; 32] {
    if key_material.len() == 64 {
        if let Ok(bytes) = hex::decode(key_material) {
            if bytes.len() == 32 {
                let mut arr = [0u8; 32];
                arr.copy_from_slice(&bytes);
                return arr;
            }
        }
    }
    if let Ok(bytes) = BASE64.decode(key_material) {
        if bytes.len() == 32 {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&bytes);
            return arr;
        }
    }
    let mut hasher = Sha256::new();
    hasher.update(key_material.as_bytes());
    let digest = hasher.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&digest);
    arr
}

/// Encrypts sensitive credentials (e.g. WhatsApp Cloud API access token) using AES-256-GCM.
/// Returns `base64(nonce_12b || ciphertext)`.
pub fn encrypt_secret(plaintext: &str, key_material: &str) -> AppResult<String> {
    let key = derive_aes_key(key_material);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|_| AppError::internal_msg("Gagal inisialisasi enkripsi"))?;

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|_| AppError::internal_msg("Gagal mengenkripsi credential"))?;

    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);
    Ok(BASE64.encode(combined))
}

pub fn decrypt_secret(encoded: &str, key_material: &str) -> AppResult<String> {
    let combined = BASE64
        .decode(encoded)
        .map_err(|_| AppError::internal_msg("Format credential terenkripsi tidak valid"))?;
    if combined.len() < 13 {
        return Err(AppError::internal_msg(
            "Panjang credential terenkripsi tidak valid",
        ));
    }

    let key = derive_aes_key(key_material);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|_| AppError::internal_msg("Gagal inisialisasi dekripsi"))?;

    let nonce = Nonce::from_slice(&combined[..12]);
    let plaintext = cipher
        .decrypt(nonce, &combined[12..])
        .map_err(|_| AppError::internal_msg("Gagal mendekripsi credential"))?;

    String::from_utf8(plaintext)
        .map_err(|_| AppError::internal_msg("Credential hasil dekripsi bukan UTF-8 valid"))
}

/// Verifies Meta WhatsApp `X-Hub-Signature-256: sha256=<hex>` using constant-time comparison.
pub fn verify_webhook_signature(body: &[u8], signature_header: Option<&str>, secret: &str) -> bool {
    let Some(header) = signature_header else {
        return false;
    };
    let Some(hex_sig) = header.strip_prefix("sha256=") else {
        return false;
    };
    let Ok(expected_bytes) = hex::decode(hex_sig.trim()) else {
        return false;
    };
    let Ok(mut mac) = <HmacSha256 as Mac>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    mac.verify_slice(&expected_bytes).is_ok()
}

/// Computes `sha256=<hex>` signature header (useful in tests & verification).
pub fn compute_webhook_signature(body: &[u8], secret: &str) -> String {
    let mut mac =
        <HmacSha256 as Mac>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key");
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_and_verify() {
        let hash = hash_password("KopiSusu123").unwrap();
        assert!(verify_password("KopiSusu123", &hash));
        assert!(!verify_password("Salah123", &hash));
    }

    #[test]
    fn password_policy_checks() {
        assert!(validate_password_policy("short1").is_err());
        assert!(validate_password_policy("allletters").is_err());
        assert!(validate_password_policy("12345678").is_err());
        assert!(validate_password_policy("Warung123").is_ok());
    }

    #[test]
    fn aes_gcm_encrypt_decrypt_roundtrip() {
        let key = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let secret = "EAAGm0PX4ZCpsBA_whatsapp_secret_token";
        let enc = encrypt_secret(secret, key).unwrap();
        assert_ne!(enc, secret);
        let dec = decrypt_secret(&enc, key).unwrap();
        assert_eq!(dec, secret);
    }

    #[test]
    fn webhook_hmac_verification() {
        let payload = br#"{"entry":[]}"#;
        let secret = "my_app_secret";
        let sig = compute_webhook_signature(payload, secret);
        assert!(verify_webhook_signature(payload, Some(&sig), secret));
        assert!(!verify_webhook_signature(
            payload,
            Some(&sig),
            "wrong_secret"
        ));
        assert!(!verify_webhook_signature(
            payload,
            Some("sha256=deadbeef"),
            secret
        ));
        assert!(!verify_webhook_signature(payload, None, secret));
    }
}
